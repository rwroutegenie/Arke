//! The apps that can open a file, as Finder's "Open With" lists them.

use std::path::{Path, PathBuf};

use super::icons::{self, class, count, file_url, object_at, pooled, send0, send1, to_text};

/// An app that can open a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenApp {
    /// What it is called: its bundle's name without `.app`.
    pub name: String,
    /// Its bundle.
    pub path: PathBuf,
    /// Whether it is the app that opens the file on a double click.
    pub default: bool,
}

fn path_of(url: icons::Object) -> Option<PathBuf> {
    to_text(send0(url, c"path")).map(PathBuf::from)
}

/// The apps that can open `file`, the default first and the rest by name. Background threads.
#[must_use]
pub fn apps_for(file: &Path) -> Vec<OpenApp> {
    pooled(|| {
        let url = file_url(file);
        let workspace = send0(class(c"NSWorkspace"), c"sharedWorkspace");
        if url.is_null() || workspace.is_null() {
            return Vec::new();
        }
        let default = path_of(send1(workspace, c"URLForApplicationToOpenURL:", url));
        let list = send1(workspace, c"URLsForApplicationsToOpenURL:", url);
        let mut apps: Vec<OpenApp> = Vec::new();
        if !list.is_null() {
            for i in 0..count(list).min(200) {
                let Some(path) = path_of(object_at(list, i)) else {
                    continue;
                };
                if apps.iter().any(|a| a.path == path) {
                    continue;
                }
                let name = path
                    .file_stem()
                    .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
                let is_default = default.as_ref() == Some(&path);
                apps.push(OpenApp {
                    name,
                    path,
                    default: is_default,
                });
            }
        }
        apps.sort_by(|a, b| {
            b.default
                .cmp(&a.default)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        apps
    })
}
