//! Tests of `markdown`: what the generator reads from a text.

use xtask::markdown::{Block, LongForm, Reference, Shape, line, scan};

fn reference(range: std::ops::Range<usize>, label: &str, shape: Shape) -> Reference {
    Reference {
        range,
        label: label.to_owned(),
        shape,
    }
}

#[test]
fn finds_both_shapes_of_a_reference_and_the_collapsed_one() {
    let text = "See [R0042], [some words][D0003] and [P0001][].\n";
    assert_eq!(
        scan(text).references,
        [
            reference(4..11, "R0042", Shape::Alone),
            reference(13..32, "D0003", Shape::Words("some words".to_owned())),
            reference(37..44, "P0001", Shape::Collapsed),
        ]
    );
}

#[test]
fn keeps_the_label_as_written_when_it_only_looks_like_an_identifier() {
    let text = "[r0042] [R42] [g7] [words][x] [x] [R] [Rx1] [Q0001]\n";
    let labels: Vec<_> = scan(text)
        .references
        .into_iter()
        .map(|reference| reference.label)
        .collect();
    assert_eq!(labels, ["r0042", "R42", "g7"]);
}

#[test]
fn leaves_code_spans_code_blocks_and_defined_links_alone() {
    let text = "`[R0042]` and [defined][R0001]\n\n```text\n[R0043]\n```\n\n    [R0044]\n\n[R0001]: https://example.org\n";
    let scan = scan(text);
    assert!(scan.references.is_empty(), "{:?}", scan.references);
    assert_eq!(scan.links, ["https://example.org"]);
}

#[test]
fn collects_the_destination_of_every_other_link() {
    let text = "[Testing](testing.md), [here](./other.md#part) and <https://example.org>\n";
    assert_eq!(
        scan(text).links,
        ["testing.md", "./other.md#part", "https://example.org"]
    );
}

#[test]
fn finds_long_forms_on_a_line_of_their_own() {
    let text = "# Title\n\nSummary.\n\n<!-- item: R0042 -->\n\n<!--item: R0001 -->\n<!-- item: R0002-->\n\n<!-- item:  -->\n\n<!-- item: R1 R2 -->\n\n<!-- other comment -->\n\n<div>html</div>\n";
    let found = scan(text).long_forms;
    assert_eq!(
        found,
        [
            LongForm {
                range: 19..40,
                label: Some("R0042".to_owned())
            },
            LongForm {
                range: 41..61,
                label: None
            },
            LongForm {
                range: 61..81,
                label: None
            },
            LongForm {
                range: 82..98,
                label: None
            },
            LongForm {
                range: 99..120,
                label: None
            },
        ]
    );
}

#[test]
fn names_a_long_form_inside_other_text() {
    let text = "Text <!-- item: R0042 --> more <!-- other --> and <b>bold</b>.\n";
    let scan = scan(text);
    assert_eq!(scan.misplaced_long_forms, [5]);
    assert_eq!(scan.long_forms, []);
}

#[test]
fn names_every_heading_with_its_level() {
    let text = "# One\n\n## Two\n\n### Three\n\n#### Four\n\n##### Five\n\n###### Six\n";
    assert_eq!(
        scan(text).headings,
        [(0, 1), (7, 2), (15, 3), (26, 4), (37, 5), (49, 6)]
    );
}

#[test]
fn tells_whether_a_text_starts_with_title_and_summary() {
    let starts = |text: &str| scan(text).starts_with_title_and_summary;
    assert!(starts("# Title\n\nSummary.\n\n## More\n"));
    assert!(!starts("Summary.\n\n# Title\n"));
    assert!(!starts("# Title\n\n## Second\n"));
    assert!(!starts("# Title\n\n---\n\nSummary.\n"));
    assert!(!starts("# Title\n"));
    assert!(!starts("## Title\n\nSummary.\n"));
    assert!(starts("# Title\n\nSummary.\n\n> ---\n"));
}

#[test]
fn counts_lines_from_one() {
    let text = "one\ntwo\nthree\n";
    assert_eq!([line(text, 0), line(text, 4), line(text, 9)], [1, 2, 3]);
}

#[test]
fn names_a_long_form_inside_a_list_a_quote_or_another_html_block() {
    let text = "# Title\n\nSummary.\n\n- An item:\n\n  <!-- item: R0001 -->\n\n> <!-- item: R0002 -->\n\n<details>\n<!-- item: R0003 -->\n</details>\n\n<!-- other -->\n";
    let scan = scan(text);
    assert!(scan.long_forms.is_empty(), "{:?}", scan.long_forms);
    assert_eq!(scan.misplaced_long_forms, [33, 57, 79]);
}

#[test]
fn names_every_block_at_the_top_level() {
    let text = "# Title\n\nSummary.\n\n## Part\n\n<!-- item: R0001 -->\n\n<!-- note -->\n\n- list\n\n---\n";
    let kinds: Vec<_> = scan(text)
        .blocks
        .into_iter()
        .map(|(_, kind)| kind)
        .collect();
    assert_eq!(
        kinds,
        [
            Block::Title,
            Block::Paragraph,
            Block::Heading,
            Block::LongForm,
            Block::Html,
            Block::Other,
            Block::Other
        ]
    );
}

#[test]
fn names_a_reference_inside_the_text_of_another_link_or_an_image() {
    let text = "[see [R0001] here](https://example.org) ![alt [R0002]](a.png) [see [x] here](b.md) [a](c.md) [R0003]\n";
    let scan = scan(text);
    assert_eq!(scan.nested_references, [5, 46]);
    assert_eq!(
        scan.references
            .into_iter()
            .map(|reference| reference.label)
            .collect::<Vec<_>>(),
        ["R0003"]
    );
    assert_eq!(scan.links, ["https://example.org", "a.png", "b.md", "c.md"]);
}

#[test]
fn finds_the_list_of_standards_at_the_top_level_only() {
    let text = "# T\n\n<!-- standards -->\n\n- <!-- standards -->\n\n<!--  standards -->\n\nA <!-- standards --> b\n";
    let scan = scan(text);
    assert_eq!(scan.standards, vec![(5..24)]);
    assert_eq!(scan.misplaced_standards, [27, 70]);
    assert!(scan.misplaced_long_forms.is_empty());
    assert_eq!(scan.blocks[1], (5, Block::Standards));
}
