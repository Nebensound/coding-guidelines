//! Tests of `build`: the pages the model gives and the findings on the way.

mod common;

use common::{Fixture, rule};

/// The worked example of the README: a rule, the definition it refers to,
/// and a page that sets the rule in.
fn worked_example() -> Fixture {
    let fixture = Fixture::new();
    fixture
        .file(
            "rules/R0042.yaml",
            "name: coverage-gate
statement: A change covers every line of code it adds or changes with a [test][D0007].
status: active
level: required
addressee: change
existing: on-touch
enforced-by:
  - pipeline
explanation: |
  A line counts as covered when at least one test runs it. How coverage is
  measured is left to the tools of each language.
rationale: |
  Uncovered code is code nobody has seen run; the gate finds it before a reader
  has to.
",
        )
        .file(
            "definitions/D0007.yaml",
            "name: test
term: test
status: active
meaning: |
  Code that runs other code and fails when that code does not behave as
  expected.
",
        )
        .file(
            "pages-src/testing.md",
            "# Testing

How a change is tested and what the tests must cover.

Tests show that a change does what it claims. [R0042] says how much of the
code they must reach.

<!-- item: R0042 -->
",
        )
        .file(
            "pages-src/index.md",
            "# Start\n\nWhere reading starts: [Testing](testing.md).\n",
        );
    fixture
}

#[test]
fn builds_the_worked_example_of_the_readme() {
    let fixture = worked_example();
    assert_eq!(fixture.findings(), Vec::<String>::new());
    assert_eq!(
        fixture.page("pages/testing.md"),
        "<!-- Generated from pages-src/testing.md. Do not edit. -->

# Testing

How a change is tested and what the tests must cover.

Tests show that a change does what it claims. [R0042 (coverage-gate)](items/R0042.md) says how much of the
code they must reach.

## R0042 (coverage-gate)

A change covers every line of code it adds or changes with a [test](items/D0007.md).

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `pipeline`

### Explanation

A line counts as covered when at least one test runs it. How coverage is
measured is left to the tools of each language.

### Rationale

Uncovered code is code nobody has seen run; the gate finds it before a reader
has to.
"
    );
    assert_eq!(
        fixture.page("pages/items/D0007.md"),
        "<!-- Generated from definitions/D0007.yaml. Do not edit. -->

# D0007 (test)

**test**: Code that runs other code and fails when that code does not behave as
expected.

- `status`: `active`
"
    );
    let pages: Vec<_> = fixture.build().pages.into_keys().collect();
    assert_eq!(
        pages,
        [
            "pages/index.md",
            "pages/items/D0007.md",
            "pages/items/R0042.md",
            "pages/testing.md"
        ]
    );
}

#[test]
fn shows_every_field_of_a_rule_in_the_order_of_the_readme() {
    let fixture = Fixture::new();
    fixture
        .file(
            "rules/R0001.yaml",
            &rule(
                "full",
                "languages: [rust, python]
repositories: [own]
applies-when: |
  A change adds code.

  Or changes it.
except: Generated code, see [R0002].
principles: [P0001]
next:
  from: 2.0.0
  level: required
  existing: required
examples: |
  ```text
  [R9999] stays text
  ```
",
            ),
        )
        .file(
            "rules/R0002.yaml",
            &rule("other", "next:\n  from: 1.0.0\n  existing: required\n"),
        )
        .file(
            "rules/R0003.yaml",
            &rule("third", "next:\n  from: 1.0.0\n  level: required\n"),
        )
        .file(
            "principles/P0001.yaml",
            "name: once\nstatus: active\nstatement: Say it once.\n",
        );
    assert_eq!(
        fixture.page("pages/items/R0001.md"),
        "<!-- Generated from rules/R0001.yaml. Do not edit. -->

# R0001 (full)

The full rule holds.

- `level`: `required`

- `status`: `active`

- `addressee`: `change`

- `languages`: `rust`, `python`

- `repositories`: `own`

- `applies-when`: A change adds code.

  Or changes it.

- `except`: Generated code, see [R0002 (other)](R0002.md).

- `existing`: `on-touch`

- `enforced-by`: `review`

- `principles`: [P0001 (once)](P0001.md)

- `next`: from `2.0.0`, `level`: `required`, `existing`: `required`

## Rationale

Why full holds.

## Examples

```text
[R9999] stays text
```
"
    );
    assert!(
        fixture
            .page("pages/items/R0002.md")
            .contains("- `next`: from `1.0.0`, `existing`: `required`\n"),
        "a step on `existing` alone"
    );
    assert!(
        fixture
            .page("pages/items/R0003.md")
            .contains("- `next`: from `1.0.0`, `level`: `required`\n"),
        "a step on `level` alone"
    );
}

#[test]
fn shows_a_principle_a_retired_definition_and_their_links() {
    let fixture = Fixture::new();
    fixture
        .file(
            "principles/P0001.yaml",
            "name: once\nstatus: active\nstatement: Say it once.\nexplanation: |\n  A copy drifts.\n",
        )
        .file("principles/P0002.yaml", "name: bare\nstatus: planned\nstatement: Bare.\n")
        .file(
            "definitions/D0001.yaml",
            "name: old\nterm: old term\nstatus: retired\nreason: See [the new one][D0002].\nreplaced-by: D0002\nmeaning: Gone.\n",
        )
        .file("definitions/D0002.yaml", "name: new\nterm: new term\nstatus: active\nmeaning: Here.\n");
    assert_eq!(
        fixture.page("pages/items/P0001.md"),
        "<!-- Generated from principles/P0001.yaml. Do not edit. -->

# P0001 (once)

Say it once.

- `status`: `active`

## Explanation

A copy drifts.
"
    );
    assert_eq!(
        fixture.page("pages/items/P0002.md"),
        "<!-- Generated from principles/P0002.yaml. Do not edit. -->\n\n# P0002 (bare)\n\nBare.\n\n- `status`: `planned`\n"
    );
    assert_eq!(
        fixture.page("pages/items/D0001.md"),
        "<!-- Generated from definitions/D0001.yaml. Do not edit. -->

# D0001 (old)

**old term**: Gone.

- `status`: `retired`
- `reason`: See [the new one](D0002.md).
- `replaced-by`: [D0002 (new)](D0002.md)
"
    );
    assert_eq!(fixture.findings(), Vec::<String>::new());
}

/// Two groups: G0001 includes G0002 and names a rule of its own that G0002
/// names as well.
fn groups() -> Fixture {
    let fixture = Fixture::new();
    fixture
        .file("rules/R0001.yaml", &rule("first", ""))
        .file("rules/R0002.yaml", &rule("second", ""))
        .file(
            "groups/G0001.yaml",
            "name: done\nstatus: active\npurpose: Before a merge.\ngroups: [G0002]\nrules: [R0001]\n",
        )
        .file("groups/G0002.yaml", "name: base\nstatus: active\nrules: [R0002, R0001]\n")
        .file(
            "pages-src/index.md",
            "# Start\n\nWhere reading starts.\n\n<!-- item: R0002 -->\n\n## Done\n\n<!-- item: G0001 -->\n",
        );
    fixture
}

#[test]
fn sets_a_group_in_with_its_resolved_rules_each_once() {
    let fixture = groups();
    assert_eq!(fixture.findings(), Vec::<String>::new());
    assert_eq!(
        fixture.page("pages/index.md"),
        "<!-- Generated from pages-src/index.md. Do not edit. -->

# Start

Where reading starts.

## R0002 (second)

The second rule holds.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`

### Rationale

Why second holds.

## Done

### G0001 (done)

Before a merge.

- `status`: `active`

#### G0002 (base)

- `status`: `active`

##### R0002 (second), set in above

It stands in full at [R0002 (second)](#r0002-second).

##### R0001 (first)

The first rule holds.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- `existing`: `on-touch`
- `enforced-by`: `review`

###### Rationale

Why first holds.

#### R0001 (first), set in above

It stands in full at [R0001 (first)](#r0001-first).
"
    );
}

#[test]
fn gives_a_group_a_page_with_its_groups_and_its_resolved_rules() {
    let fixture = groups();
    assert_eq!(
        fixture.page("pages/items/G0001.md"),
        "<!-- Generated from groups/G0001.yaml. Do not edit. -->

# G0001 (done)

Before a merge.

- `status`: `active`

## Groups

- [G0002 (base)](G0002.md)

## Rules

- [R0002 (second)](R0002.md)
- [R0001 (first)](R0001.md)
"
    );
    assert_eq!(
        fixture.page("pages/items/G0002.md"),
        "<!-- Generated from groups/G0002.yaml. Do not edit. -->

# G0002 (base)

- `status`: `active`

## Rules

- [R0002 (second)](R0002.md)
- [R0001 (first)](R0001.md)
"
    );
}

#[test]
fn names_a_group_that_includes_itself_or_what_does_not_exist() {
    let fixture = Fixture::new();
    fixture
        .file(
            "groups/G0001.yaml",
            "name: a\nstatus: active\ngroups: [G0002]\n",
        )
        .file(
            "groups/G0002.yaml",
            "name: b\nstatus: active\ngroups: [G0001, G0003]\nrules: [R0009]\n",
        )
        .file(
            "pages-src/index.md",
            "# Start\n\nSummary.\n\n<!-- item: G0001 -->\n",
        );
    assert_eq!(
        fixture.findings(),
        [
            "groups/G0001.yaml: `groups` names G0002, which includes G0001 again; a group cannot include itself",
            "groups/G0002.yaml: `groups` names G0001, which includes G0002 again; a group cannot include itself",
            "groups/G0002.yaml: `groups` names G0003, which does not exist",
            "groups/G0002.yaml: `rules` names R0009, which does not exist",
        ]
    );
    assert_eq!(
        fixture.page("pages/items/G0002.md"),
        "<!-- Generated from groups/G0002.yaml. Do not edit. -->\n\n# G0002 (b)\n\n- `status`: `active`\n\n## Groups\n\n- [G0001 (a)](G0001.md)\n"
    );
}

#[test]
fn names_every_reference_that_does_not_resolve() {
    let fixture = Fixture::new();
    fixture
        .file(
            "rules/R0001.yaml",
            &rule(
                "r",
                "principles: [P0009]\nexcept: |\n  Not [r0001].\nexamples: |\n  <!-- item: R0001 -->\n",
            ),
        )
        .file("principles/P0001.yaml", "name: p\nstatus: retired\nreason: Old.\nreplaced-by: P0002\nstatement: S.\n")
        .file(
            "pages-src/index.md",
            "# Start\n\nSee [R0009], [words][D0001], [R0001][] and [R42].\n\n<!-- item: R0001 -->\n\nText <!-- item: R0001 --> inline.\n\n<!-- item: R0001-->\n\n<!-- item: X1 -->\n\n<!-- item: P0009 -->\n",
        );
    assert_eq!(
        fixture.findings(),
        [
            "pages-src/index.md:3: `R42` is not written as an identifier, such as `R0042`",
            "pages-src/index.md:3: `[R0001][]` is no reference of the model; write `[R0001]` or `[some words][R0001]`",
            "pages-src/index.md:3: refers to D0001, which does not exist",
            "pages-src/index.md:3: refers to R0009, which does not exist",
            "pages-src/index.md:7: a long form stands on a line of its own, outside any paragraph, list, quote or other HTML block",
            "pages-src/index.md:7: follows a long form and would read as part of the item set in there; give it a heading of its own",
            "pages-src/index.md:9: is no long form as the model writes it: `<!-- item: R0042 -->`",
            "pages-src/index.md:11: `X1` is not written as an identifier, such as `R0042`",
            "pages-src/index.md:13: refers to P0009, which does not exist",
            "principles/P0001.yaml: `replaced-by`: refers to P0002, which does not exist",
            "rules/R0001.yaml: `examples`: holds a long form; a long form stands only in a page source",
            "rules/R0001.yaml: `except`: `r0001` is not written as an identifier, such as `R0042`",
            "rules/R0001.yaml: `principles`: refers to P0009, which does not exist",
        ]
    );
}

#[test]
fn names_an_inline_long_form_in_the_text_of_an_item() {
    let fixture = Fixture::new();
    fixture.file(
        "definitions/D0001.yaml",
        "name: d\nterm: d\nstatus: active\nmeaning: 'Text <!-- item: D0001 --> inline.'\n",
    );
    assert_eq!(
        fixture.findings(),
        [
            "definitions/D0001.yaml: `meaning`: holds a long form; a long form stands only in a page source"
        ]
    );
}

#[test]
fn links_a_rule_set_in_twice_on_a_page_to_where_it_stands() {
    let fixture = Fixture::new();
    fixture.file("rules/R0001.yaml", &rule("once", "")).file(
        "pages-src/index.md",
        "# Start\n\nSummary.\n\n<!-- item: R0001 -->\n<!-- item: R0001 -->\nAfter.",
    );
    let page = fixture.page("pages/index.md");
    assert!(
        page.ends_with(
            "Why once holds.\n\n## R0001 (once), set in above\n\nIt stands in full at [R0001 (once)](#r0001-once).\n\nAfter.\n"
        ),
        "{page}"
    );
}

#[test]
fn names_a_heading_below_the_sixth_level() {
    let fixture = Fixture::new();
    fixture.file("rules/R0001.yaml", &rule("deep", "")).file(
        "pages-src/index.md",
        "# Start\n\nSummary.\n\n###### Six\n\n<!-- item: R0001 -->\n",
    );
    assert_eq!(
        fixture.findings(),
        [
            "pages-src/index.md:7: sets R0001 in with headings below level 6; set it in under a higher heading"
        ]
    );
}

#[test]
fn holds_every_page_source_to_its_start() {
    let fixture = Fixture::new();
    fixture
        .file(
            "definitions/D0001.yaml",
            "name: d\nterm: d\nstatus: active\nmeaning: M.\n",
        )
        .file("pages-src/index.md", "<!-- item: D0001 -->\n\nNo title.\n");
    assert_eq!(
        fixture.findings(),
        [
            "pages-src/index.md: does not start with its title, a top-level heading, followed by its summary, a paragraph",
            "pages-src/index.md:3: follows a long form and would read as part of the item set in there; give it a heading of its own",
        ]
    );
    assert_eq!(
        fixture.page("pages/index.md"),
        "<!-- Generated from pages-src/index.md. Do not edit. -->\n\n# D0001 (d)\n\n**d**: M.\n\n- `status`: `active`\n\nNo title.\n"
    );
}

#[test]
fn reaches_every_page_from_the_start_page() {
    let fixture = Fixture::new();
    fixture
        .file(
            "pages-src/index.md",
            "# Start\n\nRead [one](./one.md#part), [the web](https://example.org) and [items](items/R0001.md).\n",
        )
        .file("pages-src/one.md", "# One\n\nGo [on](two.md) or [back](index.md).\n")
        .file("pages-src/two.md", "# Two\n\nBack to [one](one.md).\n")
        .file("pages-src/three.md", "# Three\n\nNobody links here.\n");
    assert_eq!(
        fixture.findings(),
        ["pages-src/three.md: the start page does not reach this page by links"]
    );
}

#[test]
fn names_a_missing_start_page() {
    let fixture = Fixture::bare();
    fixture.file("pages-src/one.md", "# One\n\nSummary.\n");
    assert_eq!(
        fixture.findings(),
        [
            "pages-src/index.md: the start page does not exist; every reading page is reached from it"
        ]
    );
}

#[test]
fn names_a_heading_in_the_text_of_an_item() {
    let fixture = Fixture::new();
    fixture
        .file(
            "rules/R0001.yaml",
            &rule(
                "r",
                "status: planned\napplies-when: Always.\nexplanation: |\n  # Heading\n\n  Text.\n",
            )
            .replace("status: active\n", ""),
        )
        .file(
            "groups/G0001.yaml",
            "name: g\nstatus: retired\nreason: |\n  ## Why\n\n  Old.\nrules: [R0001]\n",
        )
        .file(
            "groups/G0002.yaml",
            "name: h\nstatus: active\npurpose: |\n  ## For\n\n  All.\nrules: [R0001]\n",
        );
    assert_eq!(
        fixture.findings(),
        [
            "groups/G0001.yaml: `reason` holds a heading; the generator writes the headings where it sets the item in",
            "groups/G0002.yaml: `purpose` holds a heading; the generator writes the headings where it sets the item in",
            "rules/R0001.yaml: `explanation` holds a heading; the generator writes the headings where it sets the item in",
        ]
    );
}

#[test]
fn names_an_active_rule_on_no_reading_page() {
    let fixture = Fixture::new();
    fixture
        .file("rules/R0001.yaml", &rule("lost", ""))
        .file(
            "rules/R0002.yaml",
            &rule("planned", "").replace("status: active", "status: planned"),
        )
        .file("rules/R0003.yaml", &rule("placed", ""))
        .file(
            "pages-src/index.md",
            "# Start\n\nSummary.\n\n<!-- item: R0003 -->\n",
        );
    assert_eq!(
        fixture.findings(),
        [
            "rules/R0001.yaml: is active and stands in full on no reading page: set it in by its long form or through a group"
        ]
    );
}

#[test]
fn keeps_the_findings_of_reading() {
    let fixture = Fixture::new();
    fixture.file("rules/R0001.yaml", "name: broken\n");
    assert_eq!(fixture.findings().len(), 1);
}

#[test]
fn names_a_relative_link_in_the_text_of_an_item() {
    let fixture = Fixture::new();
    fixture.file(
        "definitions/D0001.yaml",
        "name: d\nterm: d\nstatus: active\nmeaning: |\n  See [the schema](../schemas/rule.json), [the web](https://example.org) and [mail](mailto:a@example.org).\n",
    );
    assert_eq!(
        fixture.findings(),
        [
            "definitions/D0001.yaml: `meaning`: links to `../schemas/rule.json`; a link in the text of an item is a reference or an absolute URL, since the item stands on pages in different folders"
        ]
    );
}

#[test]
fn keeps_the_list_of_fields_tight_while_no_value_spans_paragraphs() {
    let fixture = Fixture::new();
    fixture.file(
        "rules/R0001.yaml",
        &rule(
            "tight",
            "applies-when: |\n  A change adds code\n  over two lines.\n",
        ),
    );
    assert!(
        fixture.page("pages/items/R0001.md").contains(
            "- `addressee`: `change`\n- `applies-when`: A change adds code\n  over two lines.\n- `existing`: `on-touch`\n"
        ),
        "a value over two lines in one paragraph keeps the list tight"
    );
}

#[test]
fn names_text_that_follows_a_long_form_without_a_heading() {
    let fixture = Fixture::new();
    fixture.file("rules/R0001.yaml", &rule("one", "")).file(
        "pages-src/index.md",
        "# Start\n\nSummary.\n\n<!-- item: R0001 -->\n\n<!-- item: R0001 -->\n\n<!-- a note -->\n\nA connecting sentence.\n\n## Next\n\nText under its own heading.\n\n<!-- item: R0001 -->\n\n- a list\n",
    );
    assert_eq!(
        fixture.findings(),
        [
            "pages-src/index.md:11: follows a long form and would read as part of the item set in there; give it a heading of its own",
            "pages-src/index.md:19: follows a long form and would read as part of the item set in there; give it a heading of its own",
        ]
    );
}

#[test]
fn names_a_reference_inside_the_text_of_another_link() {
    let fixture = Fixture::new();
    fixture
        .file("definitions/D0001.yaml", "name: d\nterm: d\nstatus: active\nmeaning: |\n  See [the [D0001] page](https://example.org).\n")
        .file("pages-src/index.md", "# Start\n\nSummary.\n\nRead [about [D0001]](https://example.org).\n");
    assert_eq!(
        fixture.findings(),
        [
            "definitions/D0001.yaml: `meaning`: a reference stands inside the text of another link or of an image, where it cannot be a link of its own; take it out of that text",
            "pages-src/index.md:5: a reference stands inside the text of another link or of an image, where it cannot be a link of its own; take it out of that text",
        ]
    );
}

/// Rules that override one another and adopt standards, a definition beside
/// them, and the page source of the list of adopted standards.
fn overrides_and_standards() -> Fixture {
    let fixture = Fixture::new();
    fixture
        .file(
            "rules/R0001.yaml",
            &rule(
                "general",
                "standards:
  - title: Zeta guide
    url: https://example.org/zeta
    accessed: 2026-12-04
",
            ),
        )
        .file(
            "rules/R0002.yaml",
            &rule(
                "special",
                "languages: [rust]
overrides: [R0001]
standards:
  - title: Alpha standard
    url: https://example.org/alpha
    part: Section 3
    version: 4.0.3
  - title: Zeta guide
    url: https://example.org/zeta
    part: Chapter 1
    accessed: 2026-11-30
",
            )
            .replace("status: active", "status: planned"),
        )
        .file(
            "rules/R0003.yaml",
            &rule(
                "old",
                "status: retired
reason: Gone.
languages: [rust]
overrides: [R0001]
standards:
  - title: Beta
    url: https://example.org/beta
    version: '1'
",
            )
            .replace("status: active\n", ""),
        )
        .file(
            "definitions/D0001.yaml",
            "name: d\nterm: d\nstatus: active\nmeaning: M.\n",
        )
        .file(
            "pages-src/index.md",
            "# Start\n\nWhere reading starts: [standards](standards.md).\n\n<!-- item: R0001 -->\n",
        )
        .file(
            "pages-src/standards.md",
            "# Adopted standards\n\nWhat the rules adopt.\n\n<!-- standards -->\n",
        );
    fixture
}

#[test]
fn shows_overrides_the_rules_that_override_and_standards_on_the_page_of_a_rule() {
    let fixture = overrides_and_standards();
    assert_eq!(fixture.findings(), Vec::<String>::new());
    assert_eq!(
        fixture.page("pages/items/R0002.md"),
        "<!-- Generated from rules/R0002.yaml. Do not edit. -->

# R0002 (special)

The special rule holds.

- `level`: `required`
- `status`: `planned`
- `addressee`: `change`
- `languages`: `rust`
- `overrides`: [R0001 (general)](R0001.md)
- `existing`: `on-touch`
- `enforced-by`: `review`
- `standards`: [Alpha standard](https://example.org/alpha), Section 3, version 4.0.3; [Zeta guide](https://example.org/zeta), Chapter 1, read on 2026-11-30

## Rationale

Why special holds.
"
    );
    assert_eq!(
        fixture.page("pages/index.md"),
        "<!-- Generated from pages-src/index.md. Do not edit. -->

# Start

Where reading starts: [standards](standards.md).

## R0001 (general)

The general rule holds.

- `level`: `required`
- `status`: `active`
- `addressee`: `change`
- Overridden by: [R0002 (special)](items/R0002.md)
- `existing`: `on-touch`
- `enforced-by`: `review`
- `standards`: [Zeta guide](https://example.org/zeta), read on 2026-12-04

### Rationale

Why general holds.
"
    );
}

#[test]
fn lists_every_adopted_standard_with_the_rules_that_adopt_it() {
    let fixture = overrides_and_standards();
    assert_eq!(
        fixture.page("pages/standards.md"),
        "<!-- Generated from pages-src/standards.md. Do not edit. -->

# Adopted standards

What the rules adopt.

- [Alpha standard](https://example.org/alpha)
  - [R0002 (special)](items/R0002.md): Section 3, version 4.0.3
- [Zeta guide](https://example.org/zeta)
  - [R0001 (general)](items/R0001.md): read on 2026-12-04
  - [R0002 (special)](items/R0002.md): Chapter 1, read on 2026-11-30
"
    );
    fixture
        .remove("rules/R0001.yaml")
        .remove("rules/R0002.yaml")
        .remove("rules/R0003.yaml")
        .file(
            "pages-src/index.md",
            "# Start\n\nSee [standards](standards.md).\n",
        );
    assert_eq!(
        fixture.page("pages/standards.md"),
        "<!-- Generated from pages-src/standards.md. Do not edit. -->

# Adopted standards

What the rules adopt.

No rule adopts a standard yet.
"
    );
}

#[test]
fn shows_whatever_an_entry_of_standards_holds_as_text() {
    let fixture = Fixture::new();
    fixture
        .file(
            "rules/R0001.yaml",
            &rule(
                "hostile",
                "standards:
  - title: 'Foo](https://evil.example) [x'
    url: 'https://example.org/q?a=1&b=2'
    part: '[click](https://evil.example) | `x <b> \\ ~s~ #h !i _j_ &amp; a@b.example WWW.evil.example 4.0'
    version: '*1*'
",
            ),
        )
        .file(
            "pages-src/index.md",
            "# Start\n\nSee [standards](standards.md).\n\n<!-- item: R0001 -->\n",
        )
        .file(
            "pages-src/standards.md",
            "# Adopted standards\n\nWhat the rules adopt.\n\n<!-- standards -->\n",
        );
    assert_eq!(fixture.findings(), Vec::<String>::new());
    let link = "[Foo\\]\\(https\\://evil.example\\) \\[x](https://example.org/q?a=1&b=2)";
    let adoption = "\\[click\\]\\(https\\://evil.example\\) \\| \\`x \\<b\\> \\\\ \\~s\\~ \\#h \\!i \\_j\\_ \\&amp; a\\@b.example WWW\\.evil.example 4.0, version \\*1\\*";
    assert!(
        fixture
            .page("pages/items/R0001.md")
            .contains(&format!("\n- `standards`: {link}, {adoption}\n")),
        "the page of the rule shows the entry as text"
    );
    assert!(
        fixture.page("pages/standards.md").ends_with(&format!(
            "\n- {link}\n  - [R0001 (hostile)](items/R0001.md): {adoption}\n"
        )),
        "the list shows the entry as text"
    );
}

#[test]
fn names_a_list_of_standards_where_a_long_form_may_not_stand() {
    let fixture = Fixture::new();
    fixture
        .file(
            "rules/R0001.yaml",
            &rule(
                "r",
                "except: See <!-- standards --> inline.\nexamples: |\n  <!-- standards -->\n",
            ),
        )
        .file(
            "pages-src/index.md",
            "# Start\n\nSee <!-- standards --> inline.\n\n<!-- item: R0001 -->\n\n<!-- standards -->\n\n- <!-- standards -->\n\n> <!-- standards -->\n\n## After a heading\n\n<!-- standards -->\n",
        );
    assert_eq!(
        fixture.findings(),
        [
            "pages-src/index.md:3: `<!-- standards -->` stands on a line of its own, outside any paragraph, list, quote or other HTML block",
            "pages-src/index.md:7: follows a long form and would read as part of the item set in there; give it a heading of its own",
            "pages-src/index.md:9: `<!-- standards -->` stands on a line of its own, outside any paragraph, list, quote or other HTML block",
            "pages-src/index.md:11: `<!-- standards -->` stands on a line of its own, outside any paragraph, list, quote or other HTML block",
            "rules/R0001.yaml: `examples`: holds `<!-- standards -->`, which belongs only in a page source",
            "rules/R0001.yaml: `except`: holds `<!-- standards -->`, which belongs only in a page source",
        ]
    );
}
