//! "View tree size": a window that scans a folder and shows every folder and file below it,
//! biggest first, with sizes, so it is easy to see where the space went and clean it up.
//!
//! The scan never reads file contents, only listings, so a cloud file that is not on this device
//! is not downloaded. Links are not followed. The result is one tree in memory that the window
//! draws a screenful at a time.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use routgenie_core::{EntryKind, Fs};

mod view;

pub(crate) use view::{bind_keys, open};

/// A file or folder in the scanned tree.
#[derive(Debug)]
pub(crate) struct Node {
    pub(crate) name: String,
    /// Bytes: a file's own size, a folder's total of everything below it.
    pub(crate) size: u64,
    /// Files in this folder and below (1 for a file).
    pub(crate) files: u64,
    pub(crate) dir: bool,
    /// Index of the folder holding this item; the root is its own parent.
    pub(crate) parent: u32,
    /// Children, biggest first.
    pub(crate) children: Vec<u32>,
}

/// Everything below a folder. Node 0 is the folder itself.
#[derive(Debug, Default)]
pub(crate) struct Tree {
    pub(crate) root: PathBuf,
    pub(crate) nodes: Vec<Node>,
    /// Folders that could not be read.
    pub(crate) unreadable: u64,
}

impl Tree {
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
}

/// Walks `root`, calling `progress(files, bytes)` now and then. Returns `None` when `cancel` was
/// set. Runs on a background thread.
pub(crate) fn scan(
    fs: &dyn Fs,
    root: &Path,
    cancel: &AtomicBool,
    progress: &dyn Fn(u64, u64),
) -> Option<Tree> {
    let name = root.file_name().map_or_else(
        || root.to_string_lossy().into_owned(),
        |n| n.to_string_lossy().into_owned(),
    );
    let mut tree = Tree {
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
    };
    let (mut files, mut bytes) = (0_u64, 0_u64);
    let mut stack: Vec<(u32, PathBuf)> = vec![(0, root.to_path_buf())];
    while let Some((id, dir)) = stack.pop() {
        if cancel.load(Ordering::Relaxed) {
            return None;
        }
        let Ok(listing) = fs.read_dir(&dir) else {
            tree.unreadable += 1;
            continue;
        };
        for entry in listing.flatten() {
            let child = u32::try_from(tree.nodes.len()).ok()?;
            let (is_dir, size) = match entry.kind {
                EntryKind::Dir => (true, 0),
                EntryKind::File => (false, entry.size),
                EntryKind::Link { .. } => continue,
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
                files += 1;
                bytes += size;
                if files.is_multiple_of(5000) {
                    progress(files, bytes);
                }
            }
        }
    }
    progress(files, bytes);
    // Children were added after their parents, so going backwards adds each folder up before it
    // is added to its own parent.
    for id in (1..tree.nodes.len()).rev() {
        let (size, count, parent) = {
            let n = &tree.nodes[id];
            (n.size, n.files, n.parent as usize)
        };
        tree.nodes[parent].size += size;
        tree.nodes[parent].files += count;
    }
    let sizes: Vec<u64> = tree.nodes.iter().map(|n| n.size).collect();
    for node in &mut tree.nodes {
        let mut kids = std::mem::take(&mut node.children);
        kids.sort_by(|a, b| sizes[*b as usize].cmp(&sizes[*a as usize]));
        node.children = kids;
    }
    Some(tree)
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let fs = routgenie_core::RealFs;
        let tree = scan(&fs, root, &AtomicBool::new(false), &|_, _| {}).unwrap();
        assert_eq!(tree.nodes[0].size, 5410);
        assert_eq!(tree.nodes[0].files, 4);
        let names: Vec<&str> = tree.nodes[0]
            .children
            .iter()
            .map(|c| tree.nodes[*c as usize].name.as_str())
            .collect();
        assert_eq!(names, ["big", "top.bin", "small"]);
        let deep = tree.nodes.iter().position(|n| n.name == "a.bin").unwrap();
        assert_eq!(tree.path_of(deep as u32), root.join("big/deep/a.bin"));
    }

    #[test]
    fn cancelling_gives_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let fs = routgenie_core::RealFs;
        assert!(scan(&fs, dir.path(), &AtomicBool::new(true), &|_, _| {}).is_none());
    }
}
