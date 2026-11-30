//! What the generator reads from Markdown: the references in the short form,
//! the long forms, the headings, the links and whether a page source starts
//! with its title and summary.
//!
//! The text is read with a Markdown parser, so that the same characters inside
//! a code span or a code block stay text. Whether a reference names an item
//! that exists is decided elsewhere; this module only says where the
//! references stand and how they are written.

use pulldown_cmark::{BrokenLink, CowStr, Event, HeadingLevel, LinkType, Options, Parser, Tag};
use std::ops::Range;

/// A reference link whose label is meant as an identifier.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reference {
    /// Where the whole link stands in the text.
    pub range: Range<usize>,
    /// The label as it is written.
    pub label: String,
    /// How the link is written.
    pub shape: Shape,
}

/// How a reference is written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shape {
    /// `[R0042]`: the identifier alone.
    Alone,
    /// `[some words][D0003]`: words linked to the item.
    Words(String),
    /// `[R0042][]`: a form the model does not have.
    Collapsed,
}

/// A long form: an HTML comment of its own that names an item to set in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LongForm {
    /// Where the comment stands in the text, its line break included.
    pub range: Range<usize>,
    /// The identifier as written, or `None` when the comment is not written
    /// exactly as `<!-- item: R0042 -->`.
    pub label: Option<String>,
}

/// What a text holds that the generator acts on.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scan {
    /// Every reference whose label is meant as an identifier, in order.
    pub references: Vec<Reference>,
    /// Every long form, in order.
    pub long_forms: Vec<LongForm>,
    /// Where a long form stands anywhere but on a line of its own at the top
    /// level: inside a paragraph, a list, a quote or another HTML block.
    pub misplaced_long_forms: Vec<usize>,
    /// The start and the level of every heading, in order.
    pub headings: Vec<(usize, u8)>,
    /// The destination of every link that is not a reference.
    pub links: Vec<String>,
    /// Whether the text starts with a top-level heading followed by a
    /// paragraph.
    pub starts_with_title_and_summary: bool,
}

/// Reads `text`.
#[must_use]
pub fn scan(text: &str) -> Scan {
    // Every broken reference link is turned into a link, so that its range
    // and its label come out with the link's events.
    let callback = |_: BrokenLink<'_>| Some((CowStr::Borrowed(""), CowStr::Borrowed("")));
    let parser = Parser::new_with_broken_link_callback(text, Options::empty(), Some(callback));
    let mut scan = Scan::default();
    let mut depth = 0_usize;
    let mut blocks = Vec::new();
    for (event, range) in parser.into_offset_iter() {
        match event {
            Event::Start(tag) => {
                if depth == 0 {
                    blocks.push(block(&tag));
                }
                depth += 1;
                match tag {
                    Tag::Heading { level, .. } => scan.headings.push((range.start, number(level))),
                    Tag::Link {
                        link_type,
                        dest_url,
                        ..
                    } => link(&mut scan, text, range, link_type, dest_url.into_string()),
                    Tag::HtmlBlock => {
                        let written = &text[range.clone()];
                        if depth == 1 && comment_names_item(written) {
                            let label = exact_label(written);
                            scan.long_forms.push(LongForm { range, label });
                        } else if names_item_anywhere(written) {
                            scan.misplaced_long_forms.push(range.start);
                        }
                    }
                    _ => {}
                }
            }
            Event::End(_) => depth -= 1,
            Event::Rule if depth == 0 => blocks.push(Block::Other),
            Event::InlineHtml(html) if names_item_anywhere(&html) => {
                scan.misplaced_long_forms.push(range.start);
            }
            _ => {}
        }
    }
    scan.starts_with_title_and_summary =
        matches!(blocks.as_slice(), [Block::Title, Block::Paragraph, ..]);
    scan
}

/// The line of `offset` in `text`, counted from one.
#[must_use]
pub fn line(text: &str, offset: usize) -> usize {
    text[..offset].matches('\n').count() + 1
}

/// What kind of block starts at the top level, as far as the start of a page
/// source matters.
enum Block {
    Title,
    Paragraph,
    Other,
}

fn block(tag: &Tag<'_>) -> Block {
    match tag {
        Tag::Heading {
            level: HeadingLevel::H1,
            ..
        } => Block::Title,
        Tag::Paragraph => Block::Paragraph,
        _ => Block::Other,
    }
}

fn number(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

/// Records a link: a reference when it is a broken reference link whose label
/// looks like an identifier, else its destination.
fn link(scan: &mut Scan, text: &str, range: Range<usize>, link_type: LinkType, url: String) {
    let written = &text[range.clone()];
    let shape_and_label = match link_type {
        LinkType::ShortcutUnknown => Some((Shape::Alone, &written[1..written.len() - 1])),
        // The range of a collapsed link ends before its empty `[]`.
        LinkType::CollapsedUnknown => Some((Shape::Collapsed, &written[1..written.len() - 1])),
        LinkType::ReferenceUnknown => written[..written.len() - 1]
            .rsplit_once("][")
            .map(|(words, label)| (Shape::Words(words[1..].to_owned()), label)),
        _ => None,
    };
    match shape_and_label {
        Some((shape, label)) if looks_like_identifier(label) => {
            scan.references.push(Reference {
                range,
                label: label.to_owned(),
                shape,
            });
        }
        Some(_) => {}
        None => scan.links.push(url),
    }
}

/// Whether `label` is meant as an identifier: a letter of a kind, in either
/// case, followed by digits only. Whether it is a valid identifier written
/// exactly is judged by whoever resolves it.
fn looks_like_identifier(label: &str) -> bool {
    let mut chars = label.chars();
    chars.next().is_some_and(|first| "RDPGrdpg".contains(first))
        && !chars.as_str().is_empty()
        && chars.all(|char| char.is_ascii_digit())
}

/// Whether an HTML comment is meant as a long form.
fn comment_names_item(html: &str) -> bool {
    html.trim_start()
        .strip_prefix("<!--")
        .is_some_and(|rest| rest.trim_start().starts_with("item:"))
}

/// Whether any HTML comment in `html` is meant as a long form.
fn names_item_anywhere(html: &str) -> bool {
    html.match_indices("<!--")
        .any(|(start, _)| comment_names_item(&html[start..]))
}

/// The identifier of a long form written exactly as `<!-- item: R0042 -->`.
fn exact_label(written: &str) -> Option<String> {
    let label = written
        .trim_end_matches(['\n', '\r'])
        .strip_prefix("<!-- item: ")?
        .strip_suffix(" -->")?;
    (!label.is_empty() && !label.contains(char::is_whitespace)).then(|| label.to_owned())
}
