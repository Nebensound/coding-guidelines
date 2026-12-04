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

/// The line that stands for the list of every adopted standard.
pub const STANDARDS: &str = "<!-- standards -->";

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
    /// Where the line `<!-- standards -->` stands at the top level, its line
    /// break included, in order.
    pub standards: Vec<Range<usize>>,
    /// Where a long form stands anywhere but on a line of its own at the top
    /// level: inside a paragraph, a list, a quote or another HTML block.
    pub misplaced_long_forms: Vec<usize>,
    /// Where the line `<!-- standards -->` stands anywhere but on a line of
    /// its own at the top level.
    pub misplaced_standards: Vec<usize>,
    /// The start and the level of every heading, in order.
    pub headings: Vec<(usize, u8)>,
    /// The destination of every link and image a reader sees, references
    /// left unresolved.
    pub links: Vec<String>,
    /// Where a reference stands inside the text of another link or of an
    /// image, which Markdown cannot show as a link of its own. Such a
    /// reference is not among `references`.
    pub nested_references: Vec<usize>,
    /// The start and the kind of every block at the top level, in order.
    pub blocks: Vec<(usize, Block)>,
    /// Whether the text starts with a top-level heading followed by a
    /// paragraph.
    pub starts_with_title_and_summary: bool,
}

/// What kind of block stands at the top level of a text, as far as the
/// generator cares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Block {
    /// A heading of the top level.
    Title,
    /// A heading of a lower level.
    Heading,
    /// A paragraph.
    Paragraph,
    /// An HTML comment meant as a long form.
    LongForm,
    /// The line `<!-- standards -->`, which shows the list of every adopted
    /// standard.
    Standards,
    /// Any other HTML block, which shows nothing on the page.
    Html,
    /// Anything else: a list, a quote, a code block, a table or a rule.
    Other,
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
    for (event, range) in parser.into_offset_iter() {
        match event {
            Event::Start(tag) => {
                if depth == 0 {
                    let kind = block(&tag, &text[range.clone()]);
                    scan.blocks.push((range.start, kind));
                }
                depth += 1;
                match tag {
                    Tag::Heading { level, .. } => scan.headings.push((range.start, number(level))),
                    Tag::Link { link_type, .. } => link(&mut scan, text, range, link_type),
                    Tag::HtmlBlock => {
                        let written = &text[range.clone()];
                        if depth == 1 && comment_names_item(written) {
                            let label = exact_label(written);
                            scan.long_forms.push(LongForm { range, label });
                        } else if depth == 1 && is_standards(written) {
                            scan.standards.push(range);
                        } else if names_item_anywhere(written) {
                            scan.misplaced_long_forms.push(range.start);
                        } else if written.contains(STANDARDS) {
                            scan.misplaced_standards.push(range.start);
                        }
                    }
                    _ => {}
                }
            }
            Event::End(_) => depth -= 1,
            Event::Rule if depth == 0 => scan.blocks.push((range.start, Block::Other)),
            Event::InlineHtml(html) if names_item_anywhere(&html) => {
                scan.misplaced_long_forms.push(range.start);
            }
            Event::InlineHtml(html) if html.contains(STANDARDS) => {
                scan.misplaced_standards.push(range.start);
            }
            _ => {}
        }
    }
    // Read without resolving references, the text shows the links and images
    // a reader sees: their destinations, and their ranges, inside which a
    // reference cannot be a link of its own.
    let mut around = Vec::new();
    for (event, range) in Parser::new(text).into_offset_iter() {
        if let Event::Start(Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. }) = event {
            scan.links.push(dest_url.into_string());
            around.push(range);
        }
    }
    let (nested, references) = scan.references.into_iter().partition(|reference| {
        around
            .iter()
            .any(|outer| outer.start <= reference.range.start && reference.range.end <= outer.end)
    });
    scan.references = references;
    scan.nested_references = nested
        .into_iter()
        .map(|reference: Reference| reference.range.start)
        .collect();
    scan.starts_with_title_and_summary = matches!(
        scan.blocks.as_slice(),
        [(_, Block::Title), (_, Block::Paragraph), ..]
    );
    scan
}

/// The line of `offset` in `text`, counted from one.
#[must_use]
pub fn line(text: &str, offset: usize) -> usize {
    text[..offset].matches('\n').count() + 1
}

/// The kind of the top-level block that `tag` starts; `written` is its text.
fn block(tag: &Tag<'_>, written: &str) -> Block {
    match tag {
        Tag::Heading {
            level: HeadingLevel::H1,
            ..
        } => Block::Title,
        Tag::Heading { .. } => Block::Heading,
        Tag::Paragraph => Block::Paragraph,
        Tag::HtmlBlock if comment_names_item(written) => Block::LongForm,
        Tag::HtmlBlock if is_standards(written) => Block::Standards,
        Tag::HtmlBlock => Block::Html,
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

/// Records a link that is a reference: a broken reference link whose label
/// looks like an identifier.
fn link(scan: &mut Scan, text: &str, range: Range<usize>, link_type: LinkType) {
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
    if let Some((shape, label)) = shape_and_label
        && looks_like_identifier(label)
    {
        scan.references.push(Reference {
            range,
            label: label.to_owned(),
            shape,
        });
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

/// Whether an HTML block is exactly the line `<!-- standards -->`.
fn is_standards(written: &str) -> bool {
    written.trim_end_matches(['\n', '\r']) == STANDARDS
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
