//! Tests of `id`.

use xtask::id::{Id, Kind};

#[test]
fn reads_the_valid_forms() {
    for text in ["R0001", "D0042", "P9999", "G10000", "R123456"] {
        let id = Id::parse(text);
        assert_eq!(id.map(|id| id.to_string()), Some(text.to_owned()));
    }
    assert_eq!(Id::parse("D0042").map(Id::kind), Some(Kind::Definition));
}

#[test]
fn refuses_every_other_form() {
    for text in [
        "",
        "R",
        "R042",
        "R0000",
        "X0001",
        "r0001",
        "R00001",
        "R01234",
        "R0001 ",
        "R00a1",
        "R99999999999",
    ] {
        assert_eq!(Id::parse(text), None, "{text:?}");
    }
}

#[test]
fn names_kind_letter_folder_and_word() {
    let named: Vec<_> = Kind::ALL
        .iter()
        .map(|kind| (kind.letter(), kind.folder(), kind.word()))
        .collect();
    assert_eq!(
        named,
        [
            ('R', "rules", "rule"),
            ('D', "definitions", "definition"),
            ('P', "principles", "principle"),
            ('G', "groups", "group"),
        ]
    );
    assert_eq!(Kind::from_letter('G'), Some(Kind::Group));
    assert_eq!(Kind::from_letter('Q'), None);
}

#[test]
fn orders_by_kind_then_number() {
    let mut ids: Vec<_> = ["G0001", "R0002", "R0001", "D0001"]
        .into_iter()
        .filter_map(Id::parse)
        .collect();
    ids.sort();
    let written: Vec<_> = ids.iter().map(ToString::to_string).collect();
    assert_eq!(written, ["R0001", "R0002", "D0001", "G0001"]);
}
