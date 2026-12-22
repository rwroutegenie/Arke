//! "View tree size": a window that scans a folder and shows every folder and file below it,
//! biggest first, with sizes, so it is easy to see where the space went and clean it up.
//!
//! The scan fills one shared tree while the window draws it, so the first folders appear at once
//! and rows move as sizes grow. It never reads file contents, only listings, so a cloud file that
//! is not on this device is not downloaded. Links are not followed.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use routgenie_core::{EntryKind, Fs};

mod view;

pub(crate) use view::{bind_keys, open};

/// A file or folder in the scanned tree.
#[derive(Debug)]
pub(crate) struct Node {
    pub(crate) name: String,
    /// Bytes: a file's own size, a folder's total of everything below it so far.
    pub(crate) size: u64,
    /// Files in this folder and below (1 for a file).
    pub(crate) files: u64,
    pub(crate) dir: bool,
    /// Index of the folder holding this item; the root is its own parent.
    pub(crate) parent: u32,
    pub(crate) children: Vec<u32>,
}

/// Everything below a folder, as far as the scan has got. Node 0 is the folder itself.
#[derive(Debug, Default)]
pub(crate) struct Tree {
    pub(crate) root: PathBuf,
    pub(crate) nodes: Vec<Node>,
    /// Folders that could not be read.
    pub(crate) unreadable: u64,
}

/// A tree being filled by a background thread and read by the window.
#[derive(Default)]
pub(crate) struct Shared {
    pub(crate) tree: Mutex<Tree>,
    /// The scan has ended (finished or stopped).
    pub(crate) done: AtomicBool,
}

impl Tree {
    pub(crate) fn new(root: &Path) -> Self {
        let name = root.file_name().map_or_else(
            || root.to_string_lossy().into_owned(),
            |n| n.to_string_lossy().into_owned(),
        );
        Self {
            root: root.to_path_buf(),
            nodes: vec![Node {
                name,
                size: 0,
                files: 0,
                dir: true,
                parent: 0,
                children: Vec::new(),
            }],
            unreadable: 0,
        }
    }

    /// The full path of node `id`.
    pub(crate) fn path_of(&self, id: u32) -> PathBuf {
        let mut names = Vec::new();
        let mut at = id;
        while at != 0 {
            let node = &self.nodes[at as usize];
            names.push(node.name.as_str());
            at = node.parent;
        }
        let mut path = self.root.clone();
        for name in names.into_iter().rev() {
            path.push(name);
        }
        path
    }

    /// The children of `id`, biggest first.
    pub(crate) fn sorted(&self, id: u32) -> Vec<u32> {
        let mut kids = self.nodes[id as usize].children.clone();
        kids.sort_by(|a, b| {
            let (a, b) = (&self.nodes[*a as usize], &self.nodes[*b as usize]);
            b.size.cmp(&a.size).then_with(|| a.name.cmp(&b.name))
        });
        kids
    }

    /// Adds `size` bytes and `files` files to `id` and every folder above it.
    fn grow(&mut self, mut id: u32, size: u64, files: u64) {
        loop {
            let node = &mut self.nodes[id as usize];
            node.size += size;
            node.files += files;
            if id == 0 {
                break;
            }
            id = node.parent;
        }
    }

    /// Takes `id` out of the tree (it was deleted), and its size out of the folders above.
    pub(crate) fn remove(&mut self, id: u32) {
        if id == 0 {
            return;
        }
        let (size, files, parent) = {
            let n = &self.nodes[id as usize];
            (n.size, n.files, n.parent)
        };
        self.nodes[parent as usize].children.retain(|c| *c != id);
        let mut at = parent;
        loop {
            let node = &mut self.nodes[at as usize];
            node.size = node.size.saturating_sub(size);
            node.files = node.files.saturating_sub(files);
            if at == 0 {
                break;
            }
            at = node.parent;
        }
    }
}

/// Walks `root`, adding what it finds to `shared` a folder at a time. Returns whether it finished
/// (`false`: `cancel` was set). Runs on a background thread.
pub(crate) fn scan(fs: &dyn Fs, root: &Path, cancel: &AtomicBool, shared: &Shared) -> bool {
    let mut stack: Vec<(u32, PathBuf)> = vec![(0, root.to_path_buf())];
    while let Some((id, dir)) = stack.pop() {
        if cancel.load(Ordering::Relaxed) {
            return false;
        }
        let Ok(listing) = fs.read_dir(&dir) else {
            if let Ok(mut tree) = shared.tree.lock() {
                tree.unreadable += 1;
            }
            continue;
        };
        // Listed outside the lock, which the window takes to draw.
        let found: Vec<_> = listing.flatten().collect();
        let Ok(mut tree) = shared.tree.lock() else {
            return false;
        };
        let (mut bytes, mut files) = (0_u64, 0_u64);
        for entry in found {
            let (is_dir, size) = match entry.kind {
                EntryKind::Dir => (true, 0),
                EntryKind::File => (false, entry.size),
                EntryKind::Link { .. } => continue,
            };
            let Ok(child) = u32::try_from(tree.nodes.len()) else {
                return false;
            };
            tree.nodes.push(Node {
                name: entry.name.to_string(),
                size,
                files: u64::from(!is_dir),
                dir: is_dir,
                parent: id,
                children: Vec::new(),
            });
            tree.nodes[id as usize].children.push(child);
            if is_dir {
                stack.push((child, dir.join(&*entry.name)));
            } else {
                bytes += size;
                files += 1;
            }
        }
        // The new files are counted in this folder and the ones above it, once.
        if files > 0 {
            tree.grow(id, bytes, files);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(root: &Path, cancel: bool) -> (bool, Shared) {
        let shared = Shared {
            tree: Mutex::new(Tree::new(root)),
            done: AtomicBool::new(false),
        };
        let fs = routgenie_core::RealFs;
        let finished = scan(&fs, root, &AtomicBool::new(cancel), &shared);
        (finished, shared)
    }

    #[test]
    fn folders_add_up_and_sort_biggest_first() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("big/deep")).unwrap();
        std::fs::create_dir(root.join("small")).unwrap();
        std::fs::write(root.join("big/deep/a.bin"), vec![0; 5000]).unwrap();
        std::fs::write(root.join("big/b.bin"), vec![0; 100]).unwrap();
        std::fs::write(root.join("small/c.bin"), vec![0; 10]).unwrap();
        std::fs::write(root.join("top.bin"), vec![0; 300]).unwrap();
        let (finished, shared) = run(root, false);
        assert!(finished);
        let tree = shared.tree.lock().unwrap();
        assert_eq!(tree.nodes[0].size, 5410);
        assert_eq!(tree.nodes[0].files, 4);
        let names: Vec<&str> = tree
            .sorted(0)
            .iter()
            .map(|c| tree.nodes[*c as usize].name.as_str())
            .collect();
        assert_eq!(names, ["big", "top.bin", "small"]);
        let deep = tree.nodes.iter().position(|n| n.name == "a.bin").unwrap();
        assert_eq!(
            tree.path_of(u32::try_from(deep).unwrap()),
            root.join("big/deep/a.bin")
        );
    }

    #[test]
    fn removing_takes_the_size_out_of_the_folders_above() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir(root.join("d")).unwrap();
        std::fs::write(root.join("d/a.bin"), vec![0; 700]).unwrap();
        std::fs::write(root.join("b.bin"), vec![0; 50]).unwrap();
        let (_, shared) = run(root, false);
        let mut tree = shared.tree.lock().unwrap();
        let d = tree.nodes.iter().position(|n| n.name == "d").unwrap();
        tree.remove(u32::try_from(d).unwrap());
        assert_eq!((tree.nodes[0].size, tree.nodes[0].files), (50, 1));
        assert_eq!(tree.sorted(0).len(), 1);
    }

    #[test]
    fn cancelling_stops_the_scan() {
        let dir = tempfile::tempdir().unwrap();
        assert!(!run(dir.path(), true).0);
    }
}
