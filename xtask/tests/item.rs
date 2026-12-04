//! Tests of `item`.

use xtask::id::Id;
use xtask::item::{Addressee, Body, Existing, Level, Next, Standard, State, Status, read};

fn id(text: &str) -> Id {
    Id::parse(text).unwrap_or_else(|| panic!("{text} is an identifier"))
}

const RULE: &str = "\
name: coverage-gate
statement: A change covers every line it adds with a [test][D0007].
status: active
level: required
addressee: change
existing: on-touch
enforced-by:
  - pipeline
  - review
principles:
  - P0001
languages:
  - rust
repositories:
  - own
applies-when: A change adds code.
except: Generated code.
overrides:
  - R0041
standards:
  - title: A standard
    url: https://example.org/standard
    part: Chapter 2
    version: 4th edition
  - title: A page
    url: https://example.org/page
    accessed: 2026-12-04
next:
  from: 2.0.0
  level: required
explanation: |
  How to read it.
rationale: |
  Why it exists.
examples: |
  An example.
unknown-field: is left alone
";

#[test]
fn reads_every_field_of_a_rule() {
    let item = read(id("R0042"), "rules/R0042.yaml", RULE);
    let item = item.unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(item.id, id("R0042"));
    assert_eq!(item.path, "rules/R0042.yaml");
    assert_eq!(item.name, "coverage-gate");
    assert_eq!(item.status, Status::Active);
    assert_eq!(item.reason, None);
    assert_eq!(item.replaced_by, None);
    let Body::Rule(rule) = item.body else {
        panic!("a rule reads as a rule");
    };
    assert_eq!(rule.level, Level::Required);
    assert_eq!(rule.addressee, Addressee::Change);
    assert_eq!(rule.existing, Existing::OnTouch);
    assert_eq!(rule.enforced_by, ["pipeline", "review"]);
    assert_eq!(rule.principles, [id("P0001")]);
    assert_eq!(rule.languages, ["rust"]);
    assert_eq!(rule.repositories, ["own"]);
    assert_eq!(rule.applies_when.as_deref(), Some("A change adds code."));
    assert_eq!(rule.except.as_deref(), Some("Generated code."));
    assert_eq!(rule.overrides, [id("R0041")]);
    assert_eq!(
        rule.standards,
        [
            Standard {
                title: "A standard".to_owned(),
                url: "https://example.org/standard".to_owned(),
                part: Some("Chapter 2".to_owned()),
                state: State::Version("4th edition".to_owned())
            },
            Standard {
                title: "A page".to_owned(),
                url: "https://example.org/page".to_owned(),
                part: None,
                state: State::Accessed("2026-12-04".to_owned())
            }
        ]
    );
    assert_eq!(
        rule.next,
        Some(Next {
            from: "2.0.0".to_owned(),
            level: Some(Level::Required),
            existing: None
        })
    );
    assert_eq!(rule.explanation.as_deref(), Some("How to read it.\n"));
    assert_eq!(rule.rationale, "Why it exists.\n");
    assert_eq!(rule.examples.as_deref(), Some("An example.\n"));
}

#[test]
fn reads_a_definition_a_principle_and_a_group() {
    let definition = read(
        id("D0007"),
        "definitions/D0007.yaml",
        "name: test\nterm: test\nstatus: retired\nreason: Gone.\nreplaced-by: D0008\nmeaning: Code that runs code.\n",
    );
    let definition = definition.unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(definition.reason.as_deref(), Some("Gone."));
    assert_eq!(definition.replaced_by, Some(id("D0008")));
    assert_eq!(
        definition.body,
        Body::Definition {
            term: "test".to_owned(),
            meaning: "Code that runs code.".to_owned()
        }
    );
    let principle = read(
        id("P0001"),
        "principles/P0001.yaml",
        "name: p\nstatus: planned\nstatement: Say it once.\n",
    );
    assert_eq!(
        principle.map(|item| item.body),
        Ok(Body::Principle {
            statement: "Say it once.".to_owned(),
            explanation: None
        })
    );
    let group = read(
        id("G0001"),
        "groups/G0001.yaml",
        "name: g\nstatus: active\nrules: [R0001]\ngroups: [G0002]\npurpose: For all.\n",
    );
    assert_eq!(
        group.map(|item| item.body),
        Ok(Body::Group {
            rules: vec![id("R0001")],
            groups: vec![id("G0002")],
            purpose: Some("For all.".to_owned())
        })
    );
}

#[test]
fn names_what_does_not_read() {
    let broken = read(id("P0001"), "p", "name: [unclosed");
    assert!(
        broken.is_err_and(|error| error.starts_with("it is no valid YAML: ")),
        "a scan error is named"
    );
    let empty = read(id("P0001"), "p", "");
    assert!(
        empty.is_err_and(|error| error.starts_with("it does not read as a principle: ")),
        "an empty file has no fields"
    );
    let number = read(
        id("D0001"),
        "d",
        "name: 1\nstatus: active\nterm: t\nmeaning: m\n",
    );
    assert!(
        number.is_err_and(|error| error.contains("it does not read as a definition")
            && error.contains("the schema of its kind says what it must hold")),
        "a number where text belongs is named"
    );
    let key = read(
        id("G0001"),
        "g",
        "name: g\nstatus: active\n1: x\nrules: [R0001]\n",
    );
    assert!(key.is_ok(), "a key that is no text is left out");
    let group = read(id("G0001"), "g", "name: g\n");
    assert!(group.is_err_and(|error| error.contains("as a group")));
    let rule = read(id("R0001"), "r", "name: r\n");
    assert!(rule.is_err_and(|error| error.contains("as a rule")));
}

#[test]
fn names_an_identifier_of_the_wrong_kind_or_form() {
    let principle = RULE.replace("  - P0001", "  - D0001");
    assert_eq!(
        read(id("R0042"), "r", &principle).map(|item| item.id),
        Err("`principles` holds `D0001`, which is no identifier of a principle".to_owned())
    );
    let group = "name: g\nstatus: active\nrules: [R1]\n";
    assert_eq!(
        read(id("G0001"), "g", group).map(|item| item.id),
        Err("`rules` holds `R1`, which is no identifier of a rule".to_owned())
    );
    let overrides = RULE.replace("  - R0041", "  - P0041");
    assert_eq!(
        read(id("R0042"), "r", &overrides).map(|item| item.id),
        Err("`overrides` holds `P0041`, which is no identifier of a rule".to_owned())
    );
    let groups = "name: g\nstatus: active\ngroups: [R0001]\n";
    assert!(read(id("G0001"), "g", groups).is_err_and(|error| error.starts_with("`groups`")));
    let replaced = "name: p\nstatus: retired\nreason: r\nreplaced-by: R0001\nstatement: S.\n";
    assert_eq!(
        read(id("P0001"), "p", replaced).map(|item| item.id),
        Err("`replaced-by` holds `R0001`, which is no identifier of a principle".to_owned())
    );
}

#[test]
fn writes_every_value_as_the_file_does() {
    let words: Vec<_> = [Status::Planned, Status::Active, Status::Retired]
        .map(Status::word)
        .into_iter()
        .chain([Level::Required, Level::Recommended, Level::Permitted].map(Level::word))
        .chain(
            [
                Addressee::Change,
                Addressee::Repository,
                Addressee::Organization,
            ]
            .map(Addressee::word),
        )
        .chain([Existing::Exempt, Existing::OnTouch, Existing::Required].map(Existing::word))
        .collect();
    assert_eq!(
        words,
        [
            "planned",
            "active",
            "retired",
            "required",
            "recommended",
            "permitted",
            "change",
            "repository",
            "organization",
            "exempt",
            "on-touch",
            "required"
        ]
    );
}

#[test]
fn names_a_standard_with_both_or_neither_of_version_and_accessed() {
    let both = RULE.replace(
        "    accessed: 2026-12-04",
        "    accessed: 2026-12-04\n    version: '2'",
    );
    assert_eq!(
        read(id("R0042"), "r", &both).map(|item| item.id),
        Err(
            "the entry of `standards` for https://example.org/page holds both of `version` and \
             `accessed`; it holds `version` where the document has one and `accessed` where it \
             has none"
                .to_owned()
        )
    );
    let neither = RULE.replace("    accessed: 2026-12-04\n", "");
    assert_eq!(
        read(id("R0042"), "r", &neither).map(|item| item.id),
        Err(
            "the entry of `standards` for https://example.org/page holds neither of `version` \
             and `accessed`; it holds `version` where the document has one and `accessed` where \
             it has none"
                .to_owned()
        )
    );
}
