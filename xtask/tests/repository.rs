//! Tests of `repository`: reading the files and writing the pages.

mod common;

use common::{Fixture, rule};
use std::collections::BTreeMap;
use xtask::repository::{Written, load, pages, write};

fn error_of<T>(result: Result<T, xtask::finding::Error>) -> String {
    match result {
        Ok(_) => panic!("the call fails"),
        Err(error) => {
            let source = std::error::Error::source(&error).map(ToString::to_string);
            assert_eq!(source, Some(error.source.to_string()), "the source is kept");
            error.to_string()
        }
    }
}

#[test]
fn reads_items_and_page_sources_and_names_what_is_in_the_wrong_place() {
    let fixture = Fixture::new();
    fixture
        .file("rules/R0001.yaml", &rule("one", ""))
        .file("rules/D0001.yaml", "")
        .file("rules/notes.txt", "")
        .folder("rules/R0002.yaml")
        .file("principles/P0001.yaml", "name: broken\n")
        .file("pages-src/notes.txt", "")
        .folder("pages-src/sub");
    let repository = load(fixture.root()).unwrap_or_else(|error| panic!("{error}"));
    let items: Vec<_> = repository.items.keys().map(ToString::to_string).collect();
    assert_eq!(items, ["R0001"]);
    let sources: Vec<_> = repository.sources.keys().cloned().collect();
    assert_eq!(sources, ["index.md"]);
    let findings: Vec<_> = repository
        .findings
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        findings,
        [
            "rules/D0001.yaml: is no item file: this folder holds one file per rule named after its identifier, such as `R0001.yaml`",
            "rules/R0002.yaml: is no item file: this folder holds one file per rule named after its identifier, such as `R0001.yaml`",
            "rules/notes.txt: is no item file: this folder holds one file per rule named after its identifier, such as `R0001.yaml`",
            "principles/P0001.yaml: it does not read as a principle: missing field `statement`; the schema of its kind says what it must hold",
            "pages-src/notes.txt: is no page source: a page source is a Markdown file directly in pages-src/",
            "pages-src/sub: is no page source: a page source is a Markdown file directly in pages-src/",
        ]
    );
}

#[test]
fn reads_a_missing_folder_as_empty() {
    let fixture = Fixture::new();
    fixture.remove("groups").remove("pages");
    let repository = load(fixture.root()).unwrap_or_else(|error| panic!("{error}"));
    assert!(repository.items.is_empty() && repository.findings.is_empty());
    assert!(pages(fixture.root()).is_ok_and(|pages| pages.is_empty()));
}

#[test]
fn fails_on_a_folder_or_file_it_cannot_read() {
    let fixture = Fixture::new();
    fixture.remove("rules").file("rules", "");
    let listed = error_of(load(fixture.root()));
    assert!(
        listed.starts_with("cannot list ")
            && listed.ends_with("rules: Not a directory (os error 20)"),
        "{listed}"
    );

    let fixture = Fixture::new();
    fixture.remove("pages-src").file("pages-src", "");
    assert!(error_of(load(fixture.root())).starts_with("cannot list "));

    let fixture = Fixture::new();
    fixture.bytes("rules/R0001.yaml", &[0xff, 0xfe]);
    let read = error_of(load(fixture.root()));
    assert!(
        read.starts_with("cannot read ") && read.contains("R0001.yaml"),
        "{read}"
    );

    let fixture = Fixture::new();
    fixture.bytes("pages-src/other.md", &[0xff]);
    assert!(error_of(load(fixture.root())).starts_with("cannot read "));
}

#[test]
fn reads_the_generated_pages_but_the_readme() {
    let fixture = Fixture::new();
    fixture
        .file("pages/index.md", "start")
        .file("pages/notes.txt", "")
        .file("pages/items/R0001.md", "rule")
        .folder("pages/items/R0002.md");
    let found = pages(fixture.root()).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(
        found,
        BTreeMap::from([
            ("pages/index.md".to_owned(), "start".to_owned()),
            ("pages/items/R0001.md".to_owned(), "rule".to_owned()),
        ])
    );
    fixture.bytes("pages/items/R0003.md", &[0xff]);
    assert!(error_of(pages(fixture.root())).starts_with("cannot read "));
    fixture.remove("pages/items").file("pages/items", "");
    assert!(error_of(pages(fixture.root())).starts_with("cannot list "));
}

#[test]
fn writes_what_differs_and_removes_what_nothing_generates() {
    let fixture = Fixture::new();
    fixture
        .file("pages/index.md", "old")
        .file("pages/kept.md", "same")
        .file("pages/items/R0009.md", "stale");
    let wanted = BTreeMap::from([
        ("pages/index.md".to_owned(), "new".to_owned()),
        ("pages/kept.md".to_owned(), "same".to_owned()),
        ("pages/items/R0001.md".to_owned(), "rule".to_owned()),
    ]);
    let written = write(fixture.root(), &wanted).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(
        written,
        Written {
            written: vec![
                "pages/index.md".to_owned(),
                "pages/items/R0001.md".to_owned()
            ],
            removed: vec!["pages/items/R0009.md".to_owned()],
        }
    );
    assert_eq!(fixture.text("pages/index.md"), "new");
    assert_eq!(fixture.text("pages/items/R0001.md"), "rule");
    assert!(!fixture.exists("pages/items/R0009.md"));
    assert_eq!(fixture.text("pages/README.md"), "# Folder\n");
    let again = write(fixture.root(), &wanted).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(again, Written::default());
}

#[test]
fn fails_on_a_page_it_cannot_write() {
    let wanted = BTreeMap::from([("pages/index.md".to_owned(), "new".to_owned())]);

    let fixture = Fixture::new();
    fixture.file("pages/items", "");
    assert!(error_of(write(fixture.root(), &wanted)).starts_with("cannot create "));

    let fixture = Fixture::new();
    fixture.bytes("pages/old.md", &[0xff]);
    assert!(error_of(write(fixture.root(), &wanted)).starts_with("cannot read "));

    let fixture = Fixture::new();
    fixture.folder("pages/index.md");
    let failed = error_of(write(fixture.root(), &wanted));
    assert!(
        failed.starts_with("cannot write ") && failed.contains("index.md"),
        "{failed}"
    );
}

#[test]
fn passes_over_hidden_files_and_spares_the_readme_of_every_page_folder() {
    let fixture = Fixture::new();
    fixture
        .file("rules/.DS_Store", "")
        .file("pages-src/.index.md.swp", "")
        .file("pages/items/README.md", "# Item pages\n")
        .file("pages/items/.DS_Store", "");
    let repository = load(fixture.root()).unwrap_or_else(|error| panic!("{error}"));
    assert!(repository.findings.is_empty(), "{:?}", repository.findings);
    let wanted = BTreeMap::from([("pages/index.md".to_owned(), "start".to_owned())]);
    let written = write(fixture.root(), &wanted).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(written.removed, Vec::<String>::new());
    assert_eq!(fixture.text("pages/items/README.md"), "# Item pages\n");
}
