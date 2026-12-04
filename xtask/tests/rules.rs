//! Tests of `rules`: what the model demands of `overrides` and `standards`.

mod common;

use common::{Fixture, rule};

/// A planned rule, which binds nobody and needs no reading page.
fn planned(name: &str, extra: &str) -> String {
    rule(name, extra).replace("status: active", "status: planned")
}

#[test]
fn passes_a_rule_that_overrides_a_wider_one_and_a_chain() {
    let fixture = Fixture::new();
    fixture
        .file("rules/R0001.yaml", &planned("general", ""))
        .file(
            "rules/R0002.yaml",
            &planned("rust", "languages: [rust]\noverrides: [R0001]\n"),
        )
        .file(
            "rules/R0003.yaml",
            &planned(
                "rust-tests",
                "languages: [rust]\napplies-when: A change adds tests.\noverrides: [R0002, R0001]\n",
            ),
        )
        .file(
            "rules/R0004.yaml",
            &planned("languages", "languages: [rust, python]\nrepositories: [own, foreign]\n"),
        )
        .file(
            "rules/R0005.yaml",
            &planned(
                "lower",
                "languages: [python, rust]\nrepositories: [customer, public, foreign]\noverrides: [R0004]\n",
            ),
        )
        .file(
            "rules/R0006.yaml",
            &planned("fewer", "languages: [python]\nrepositories: [own]\noverrides: [R0004]\n"),
        )
        .file(
            "rules/R0007.yaml",
            &planned("own", "repositories: [own]\noverrides: [R0001]\n"),
        )
        .file(
            "rules/R0008.yaml",
            &planned("public", "repositories: [public]\noverrides: [R0007]\n"),
        )
        .file(
            "rules/R0009.yaml",
            &planned("code", "applies-when: A change adds code.\n"),
        )
        .file(
            "rules/R0010.yaml",
            &planned(
                "tests",
                "applies-when: A change adds tests.\noverrides: [R0009]\n",
            ),
        )
        .file(
            "principles/P0001.yaml",
            "name: p\nstatus: active\nstatement: S.\n",
        );
    assert_eq!(fixture.findings(), Vec::<String>::new());
}

#[test]
fn names_a_rule_that_overrides_itself_or_a_retired_rule() {
    let fixture = Fixture::new();
    fixture
        .file(
            "rules/R0001.yaml",
            &planned(
                "itself",
                "applies-when: Always.\noverrides: [R0001, R0009]\n",
            ),
        )
        .file(
            "rules/R0002.yaml",
            &rule("old", "status: retired\nreason: Gone.\n").replace("status: active\n", ""),
        )
        .file(
            "rules/R0003.yaml",
            &rule("active", "applies-when: Always.\noverrides: [R0002]\n"),
        )
        .file(
            "rules/R0004.yaml",
            &planned("planned", "applies-when: Always.\noverrides: [R0002]\n"),
        )
        .file(
            "pages-src/index.md",
            "# Start\n\nWhere reading starts.\n\n<!-- item: R0003 -->\n",
        );
    assert_eq!(
        fixture.findings(),
        [
            "rules/R0001.yaml: `overrides` names R0001, the rule itself; a rule overrides only other rules",
            "rules/R0001.yaml: `overrides`: refers to R0009, which does not exist",
            "rules/R0003.yaml: `overrides` names R0002, which is retired; an active rule overrides only a rule that is not",
        ]
    );
}

#[test]
fn names_every_rule_on_a_cycle() {
    let fixture = Fixture::new();
    let cycle = [("R0001", "R0002"), ("R0002", "R0003"), ("R0003", "R0001")];
    for (id, named) in cycle {
        fixture.file(
            &format!("rules/{id}.yaml"),
            &planned(
                &id.to_lowercase(),
                &format!("applies-when: Case {id}.\noverrides: [{named}]\n"),
            ),
        );
    }
    fixture.file(
        "rules/R0004.yaml",
        &planned(
            "outside",
            "applies-when: Always.\noverrides: [R0001, R0004]\n",
        ),
    );
    assert_eq!(
        fixture.findings(),
        [
            "rules/R0001.yaml: `overrides` leads back to the rule itself: R0001 overrides R0002, which overrides R0003, which overrides R0001; a rule cannot override itself through others",
            "rules/R0002.yaml: `overrides` leads back to the rule itself: R0002 overrides R0003, which overrides R0001, which overrides R0002; a rule cannot override itself through others",
            "rules/R0003.yaml: `overrides` leads back to the rule itself: R0003 overrides R0001, which overrides R0002, which overrides R0003; a rule cannot override itself through others",
            "rules/R0004.yaml: `overrides` names R0004, the rule itself; a rule overrides only other rules",
        ]
    );
}

#[test]
fn names_a_rule_that_overrides_one_with_another_addressee() {
    let fixture = Fixture::new();
    fixture
        .file("rules/R0001.yaml", &planned("general", ""))
        .file(
            "rules/R0002.yaml",
            &planned("special", "applies-when: Always.\noverrides: [R0001]\n")
                .replace("addressee: change", "addressee: repository"),
        );
    assert_eq!(
        fixture.findings(),
        [
            "rules/R0002.yaml: `overrides` names R0001, whose `addressee` is `change`, not `repository`; a rule overrides only a rule with the same addressee",
        ]
    );
}

#[test]
fn names_a_rule_wider_than_the_one_it_overrides() {
    let fixture = Fixture::new();
    fixture
        .file(
            "rules/R0001.yaml",
            &planned("general", "languages: [rust]\nrepositories: [internal]\n"),
        )
        .file(
            "rules/R0002.yaml",
            &planned(
                "more-languages",
                "languages: [rust, python]\nrepositories: [customer]\noverrides: [R0001]\n",
            ),
        )
        .file(
            "rules/R0003.yaml",
            &planned(
                "every-language",
                "repositories: [internal]\napplies-when: Always.\noverrides: [R0001]\n",
            ),
        )
        .file(
            "rules/R0004.yaml",
            &planned(
                "higher-node",
                "languages: [rust]\nrepositories: [own]\noverrides: [R0001]\n",
            ),
        )
        .file(
            "rules/R0005.yaml",
            &planned(
                "other-node",
                "languages: [rust]\nrepositories: [public, elsewhere]\noverrides: [R0001]\n",
            ),
        )
        .file(
            "rules/R0006.yaml",
            &planned(
                "everywhere",
                "languages: [rust]\napplies-when: Always.\noverrides: [R0001]\n",
            ),
        )
        .file(
            "rules/R0007.yaml",
            &planned("conditional", "applies-when: |\n  A change adds code.\n"),
        )
        .file(
            "rules/R0008.yaml",
            &planned("no-condition", "languages: [rust]\noverrides: [R0007]\n"),
        )
        .file(
            "rules/R0009.yaml",
            &planned(
                "same-condition",
                "languages: [rust]\napplies-when: A change adds code.\noverrides: [R0007]\n",
            ),
        );
    let wider_languages = "`overrides` names R0001, but its `languages` are not among those of R0001; a rule that overrides another is not wider than it";
    let wider_repositories = "`overrides` names R0001, but its `repositories` reach places those of R0001 do not; a rule that overrides another is not wider than it";
    assert_eq!(
        fixture.findings(),
        [
            format!("rules/R0002.yaml: {wider_languages}"),
            format!("rules/R0003.yaml: {wider_languages}"),
            format!("rules/R0004.yaml: {wider_repositories}"),
            format!("rules/R0005.yaml: {wider_repositories}"),
            format!("rules/R0006.yaml: {wider_repositories}"),
            "rules/R0008.yaml: `overrides` names R0007, which has an `applies-when`, but carries none; a rule without a condition is wider than one with a condition".to_owned(),
            "rules/R0009.yaml: `overrides` names R0007, whose `applies-when` is the same as its own; a rule that overrides another sets a condition of its own".to_owned(),
        ]
    );
}

#[test]
fn names_a_rule_with_the_same_reach_as_the_one_it_overrides() {
    let fixture = Fixture::new();
    fixture
        .file("rules/R0001.yaml", &planned("general", ""))
        .file("rules/R0002.yaml", &planned("same", "overrides: [R0001]\n"))
        .file(
            "rules/R0003.yaml",
            &planned(
                "narrow",
                "languages: [rust, python]\nrepositories: [public]\n",
            ),
        )
        .file(
            "rules/R0004.yaml",
            &planned(
                "reordered",
                "languages: [python, rust]\nrepositories: [public]\noverrides: [R0003]\n",
            ),
        )
        .file("rules/R0005.yaml", &planned("own", "repositories: [own]\n"))
        .file(
            "rules/R0006.yaml",
            &planned(
                "split",
                "repositories: [public, internal]\noverrides: [R0005]\n",
            ),
        );
    let same = |id: &str, named: &str| {
        format!(
            "rules/{id}.yaml: `overrides` names {named} but is narrower by neither `languages`, `repositories` nor `applies-when`; a rule that takes the place of another everywhere retires it with `replaced-by`"
        )
    };
    assert_eq!(
        fixture.findings(),
        [
            same("R0002", "R0001"),
            same("R0004", "R0003"),
            same("R0006", "R0005")
        ]
    );
}

#[test]
fn holds_every_day_read_to_the_calendar() {
    let fixture = Fixture::new();
    let entry = |url: &str, accessed: &str| {
        format!(
            "  - title: Doc\n    url: https://example.org/{url}\n    accessed: \"{accessed}\"\n"
        )
    };
    let good: String = [
        ("leap", "2024-02-29"),
        ("century", "2000-02-29"),
        ("long", "2026-01-31"),
        ("short", "2026-04-30"),
        ("february", "2026-02-28"),
    ]
    .iter()
    .map(|(url, day)| entry(url, day))
    .collect();
    let bad: String = [
        ("not-leap", "1900-02-29"),
        ("not-leap-either", "2026-02-29"),
        ("thirty", "2026-04-31"),
        ("month", "2026-13-01"),
        ("zero", "2026-00-10"),
        ("day", "2026-01-00"),
        ("form", "2026-1-01"),
        ("slash", "2026/01/01"),
        ("letters", "2026-0a-01"),
    ]
    .iter()
    .map(|(url, day)| entry(url, day))
    .collect();
    fixture
        .file(
            "rules/R0001.yaml",
            &planned("good", &format!("standards:\n{good}")),
        )
        .file(
            "rules/R0002.yaml",
            &planned("bad", &format!("standards:\n{bad}")),
        );
    let finding = |url: &str, day: &str| {
        format!(
            "rules/R0002.yaml: `standards`: the entry for https://example.org/{url} has `accessed` `{day}`, which is no day of the calendar"
        )
    };
    assert_eq!(
        fixture.findings(),
        [
            finding("day", "2026-01-00"),
            finding("form", "2026-1-01"),
            finding("letters", "2026-0a-01"),
            finding("month", "2026-13-01"),
            finding("not-leap", "1900-02-29"),
            finding("not-leap-either", "2026-02-29"),
            finding("slash", "2026/01/01"),
            finding("thirty", "2026-04-31"),
            finding("zero", "2026-00-10"),
        ]
    );
}

#[test]
fn names_a_standard_adopted_twice_with_the_same_part() {
    let fixture = Fixture::new();
    fixture.file(
        "rules/R0001.yaml",
        &planned(
            "twice",
            "standards:
  - title: Doc
    url: https://example.org/doc
    version: '1.0'
  - title: Doc
    url: https://example.org/doc
    version: '2.0'
  - title: Doc
    url: https://example.org/doc
    part: Chapter 2
    version: '1.0'
  - title: Doc
    url: https://example.org/doc
    part: Chapter 3
    version: '1.0'
  - title: Doc
    url: https://example.org/doc
    part: Chapter 2
    accessed: 2026-12-04
  - title: Other
    url: https://example.org/other
    accessed: 2026-12-04
",
        ),
    );
    assert_eq!(
        fixture.findings(),
        [
            "rules/R0001.yaml: `standards` names https://example.org/doc for the part `Chapter 2` twice; one entry says what the rule adopts of it",
            "rules/R0001.yaml: `standards` names https://example.org/doc for the whole document twice; one entry says what the rule adopts of it",
        ]
    );
}
