//! Reading the repository and writing its pages: the only place that touches
//! the file system.

use crate::finding::{Error, Finding};
use crate::id::{Id, Kind};
use crate::item::{self, Item};
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

/// The folder of the page sources.
pub const SOURCES: &str = "pages-src";
/// The folder of the generated reading pages.
pub const PAGES: &str = "pages";
/// The folder of the generated page of every item.
pub const ITEM_PAGES: &str = "pages/items";
/// The file in each folder that describes the folder; it is neither an item
/// nor a page.
pub const README: &str = "README.md";

/// What the generator works from.
#[derive(Debug, Default)]
pub struct Repository {
    /// Every item that reads, by its identifier.
    pub items: BTreeMap<Id, Item>,
    /// The text of every page source, by its file name.
    pub sources: BTreeMap<String, String>,
    /// What does not read: files in the wrong place and item files that do
    /// not read as their kind.
    pub findings: Vec<Finding>,
}

/// Reads the items and the page sources below `root`.
///
/// # Errors
///
/// When a folder cannot be listed or a file cannot be read as UTF-8 text.
pub fn load(root: &Path) -> Result<Repository, Error> {
    let mut repository = Repository::default();
    for kind in Kind::ALL {
        for entry in entries(&root.join(kind.folder()))? {
            let path = format!("{}/{}", kind.folder(), entry.name);
            let id = entry
                .name
                .strip_suffix(".yaml")
                .and_then(Id::parse)
                .filter(|id| id.kind() == kind && entry.file);
            match id {
                Some(id) => match item::read(id, &path, &read(&root.join(&path))?) {
                    Ok(item) => {
                        repository.items.insert(id, item);
                    }
                    Err(message) => repository.findings.push(Finding::file(&path, message)),
                },
                None if entry.name == README => {}
                None => repository.findings.push(Finding::file(
                    &path,
                    format!(
                        "is no item file: this folder holds one file per {} named after its \
                         identifier, such as `{}0001.yaml`",
                        kind.word(),
                        kind.letter()
                    ),
                )),
            }
        }
    }
    for entry in entries(&root.join(SOURCES))? {
        let path = format!("{SOURCES}/{}", entry.name);
        if entry.name == README {
            continue;
        }
        if entry.file && is_markdown(&entry.name) {
            let text = read(&root.join(&path))?;
            repository.sources.insert(entry.name, text);
        } else {
            repository.findings.push(Finding::file(
                &path,
                "is no page source: a page source is a Markdown file directly in pages-src/"
                    .to_owned(),
            ));
        }
    }
    Ok(repository)
}

/// The generated pages as they lie in the repository, by their path relative
/// to the root: every Markdown file in `pages/` and `pages/items/` but the
/// README of each folder.
///
/// # Errors
///
/// When a folder cannot be listed or a page cannot be read as UTF-8 text.
pub fn pages(root: &Path) -> Result<BTreeMap<String, String>, Error> {
    let mut pages = BTreeMap::new();
    for folder in [PAGES, ITEM_PAGES] {
        for entry in entries(&root.join(folder))? {
            let path = format!("{folder}/{}", entry.name);
            if entry.file && is_markdown(&entry.name) && entry.name != README {
                let text = read(&root.join(&path))?;
                pages.insert(path, text);
            }
        }
    }
    Ok(pages)
}

/// What writing the pages changed.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Written {
    /// The pages written because they were missing or differed.
    pub written: Vec<String>,
    /// The generated pages removed because nothing generates them any more.
    pub removed: Vec<String>,
}

/// Makes the generated pages below `root` exactly `wanted`: writes what is
/// missing or differs and removes what nothing generates any more.
///
/// # Errors
///
/// When a folder cannot be created or listed, or a page cannot be read,
/// written or removed.
pub fn write(root: &Path, wanted: &BTreeMap<String, String>) -> Result<Written, Error> {
    let folder = root.join(ITEM_PAGES);
    fs::create_dir_all(&folder).map_err(fail("create", &folder))?;
    let present = pages(root)?;
    let mut changes: Vec<(&String, Option<&String>)> = present
        .keys()
        .filter(|path| !wanted.contains_key(*path))
        .map(|path| (path, None))
        .collect();
    changes.extend(
        wanted
            .iter()
            .filter(|(path, text)| present.get(*path) != Some(*text))
            .map(|(path, text)| (path, Some(text))),
    );
    let mut written = Written::default();
    for (path, text) in changes {
        let file = root.join(path);
        let (done, action, list) = match text {
            Some(text) => (fs::write(&file, text), "write", &mut written.written),
            None => (fs::remove_file(&file), "remove", &mut written.removed),
        };
        done.map_err(fail(action, &file))?;
        list.push(path.clone());
    }
    Ok(written)
}

/// An entry of a folder.
struct Entry {
    name: String,
    file: bool,
}

/// The entries of `folder`, sorted by name, without hidden ones such as the
/// `.DS_Store` of macOS or the swap file of an editor; none when the folder
/// does not exist.
fn entries(folder: &Path) -> Result<Vec<Entry>, Error> {
    if !folder.exists() {
        return Ok(Vec::new());
    }
    let found = fs::read_dir(folder)
        .and_then(Iterator::collect::<io::Result<Vec<_>>>)
        .map_err(fail("list", folder))?;
    let mut entries: Vec<_> = found
        .into_iter()
        .filter(|entry| !entry.file_name().to_string_lossy().starts_with('.'))
        .map(|entry| Entry {
            name: entry.file_name().to_string_lossy().into_owned(),
            file: entry.path().is_file(),
        })
        .collect();
    entries.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(entries)
}

/// Whether `name` is the name of a Markdown file. The ending is compared as
/// written: the model names its files `.md`.
fn is_markdown(name: &str) -> bool {
    Path::new(name)
        .extension()
        .is_some_and(|ending| ending == "md")
}

/// The text of the file at `path`.
fn read(path: &Path) -> Result<String, Error> {
    fs::read_to_string(path).map_err(fail("read", path))
}

/// Turns an error of the file system into one that says what was to be done
/// with which path.
fn fail(action: &'static str, path: &Path) -> impl FnOnce(io::Error) -> Error {
    let path = path.to_path_buf();
    move |source| Error {
        action,
        path,
        source,
    }
}
