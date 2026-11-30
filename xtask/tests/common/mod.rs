//! A repository of the guidelines in a temporary folder, for the tests.

#![allow(
    dead_code,
    reason = "each test file uses a different part of the fixture"
)]

use std::fs;
use std::path::Path;
use tempfile::TempDir;
use xtask::build::{Build, build};
use xtask::repository::load;

/// A repository with every folder of the model, each with its README.
pub struct Fixture {
    dir: TempDir,
}

impl Fixture {
    /// An empty repository with the start page.
    pub fn new() -> Fixture {
        let fixture = Fixture::bare();
        fixture.file("pages-src/index.md", "# Start\n\nWhere reading starts.\n");
        fixture
    }

    /// A repository with the folders and their READMEs only.
    pub fn bare() -> Fixture {
        let dir = tempfile::tempdir().unwrap_or_else(|error| panic!("a temporary folder: {error}"));
        let fixture = Fixture { dir };
        for folder in [
            "rules",
            "definitions",
            "principles",
            "groups",
            "pages-src",
            "pages",
        ] {
            fixture.file(&format!("{folder}/README.md"), "# Folder\n");
        }
        fixture
    }

    /// The root of the repository.
    pub fn root(&self) -> &Path {
        self.dir.path()
    }

    /// Writes `text` to `path` below the root, creating its folders.
    pub fn file(&self, path: &str, text: &str) -> &Fixture {
        self.bytes(path, text.as_bytes())
    }

    /// Writes `bytes` to `path` below the root, creating its folders.
    pub fn bytes(&self, path: &str, bytes: &[u8]) -> &Fixture {
        let file = self.root().join(path);
        if let Some(parent) = file.parent() {
            fs::create_dir_all(parent).unwrap_or_else(|error| panic!("{path}: {error}"));
        }
        fs::write(&file, bytes).unwrap_or_else(|error| panic!("{path}: {error}"));
        self
    }

    /// Creates the folder `path` below the root.
    pub fn folder(&self, path: &str) -> &Fixture {
        fs::create_dir_all(self.root().join(path))
            .unwrap_or_else(|error| panic!("{path}: {error}"));
        self
    }

    /// Removes the file or folder `path` below the root.
    pub fn remove(&self, path: &str) -> &Fixture {
        let target = self.root().join(path);
        let removed = if target.is_dir() {
            fs::remove_dir_all(&target)
        } else {
            fs::remove_file(&target)
        };
        removed.unwrap_or_else(|error| panic!("{path}: {error}"));
        self
    }

    /// The text of `path` below the root.
    pub fn text(&self, path: &str) -> String {
        fs::read_to_string(self.root().join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
    }

    /// Whether `path` exists below the root.
    pub fn exists(&self, path: &str) -> bool {
        self.root().join(path).exists()
    }

    /// The repository read and built.
    pub fn build(&self) -> Build {
        let repository = load(self.root()).unwrap_or_else(|error| panic!("{error}"));
        build(&repository)
    }

    /// The findings of the build as they are printed.
    pub fn findings(&self) -> Vec<String> {
        self.build()
            .findings
            .iter()
            .map(ToString::to_string)
            .collect()
    }

    /// The page at `path` as the build writes it.
    pub fn page(&self, path: &str) -> String {
        let built = self.build();
        built
            .pages
            .get(path)
            .unwrap_or_else(|| panic!("{path} is built; built are {:?}", built.pages.keys()))
            .clone()
    }
}

/// A rule file with the fields the model requires and `extra` lines after
/// them.
pub fn rule(name: &str, extra: &str) -> String {
    format!(
        "name: {name}\nstatement: The {name} rule holds.\nstatus: active\nlevel: required\n\
         addressee: change\nexisting: on-touch\nenforced-by:\n  - review\n\
         rationale: |\n  Why {name} holds.\n{extra}"
    )
}
