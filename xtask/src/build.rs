//! The pages, built from the items and the page sources, and everything the
//! model demands that only shows while building them.
//!
//! Building and checking are one pass: a reference is resolved where it is
//! set into a page, so the pass that writes the link is the pass that finds a
//! reference to nothing. `check model` runs the pass and reports its findings;
//! `gen pages` writes its pages only when it has none.

use crate::finding::Finding;
use crate::id::Id;
use crate::item::{Body, Item, Rule, Standard, State, Status};
use crate::markdown::{self, Block, STANDARDS, Scan, Shape};
use crate::repository::{ITEM_PAGES, PAGES, Repository, SOURCES};
use crate::rules;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

/// The start page among the page sources.
pub const START: &str = "index.md";

/// The deepest heading Markdown has.
const DEEPEST: u8 = 6;

/// The pages and what the model has to say.
#[derive(Debug, Default)]
pub struct Build {
    /// Every generated page by its path relative to the repository root.
    pub pages: BTreeMap<String, String>,
    /// Every finding, each once, in order.
    pub findings: BTreeSet<Finding>,
}

/// Builds every page of `repository` and checks the model on the way.
#[must_use]
pub fn build(repository: &Repository) -> Build {
    let mut findings: BTreeSet<Finding> = repository.findings.iter().cloned().collect();
    findings.extend(rules::check(&repository.items));
    let mut pages = BTreeMap::new();
    let mut placed = BTreeSet::new();
    let mut scans = BTreeMap::new();
    for (name, text) in &repository.sources {
        let path = format!("{SOURCES}/{name}");
        let scan = markdown::scan(text);
        if !scan.starts_with_title_and_summary {
            findings.insert(Finding::file(
                &path,
                "does not start with its title, a top-level heading, followed by its \
                 summary, a paragraph"
                    .to_owned(),
            ));
        }
        let mut page = Page::new(&repository.items, "items/", &mut findings);
        let body = page.source(&path, text, &scan);
        placed.append(&mut page.placed);
        pages.insert(format!("{PAGES}/{name}"), generated(&path, &body));
        scans.insert(name.as_str(), scan);
    }
    reachable(&scans, &mut findings);
    for item in repository.items.values() {
        let mut page = Page::new(&repository.items, "", &mut findings);
        let body = page.item(item);
        pages.insert(
            format!("{ITEM_PAGES}/{}.md", item.id),
            generated(&item.path, &body),
        );
        for (field, text) in texts(item) {
            if !markdown::scan(text).headings.is_empty() {
                findings.insert(Finding::file(
                    &item.path,
                    format!(
                        "`{field}` holds a heading; the generator writes the headings where it \
                         sets the item in"
                    ),
                ));
            }
        }
        let active_rule = matches!(item.body, Body::Rule(_)) && item.status == Status::Active;
        if active_rule && !placed.contains(&item.id) {
            findings.insert(Finding::file(
                &item.path,
                "is active and stands in full on no reading page: set it in by its long form or \
                 through a group"
                    .to_owned(),
            ));
        }
    }
    Build { pages, findings }
}

/// A generated page: the line that names its source, then its body.
fn generated(source: &str, body: &str) -> String {
    format!("<!-- Generated from {source}. Do not edit. -->\n\n{body}")
}

/// Every text of `item` that holds Markdown, with the name of its field.
fn texts(item: &Item) -> Vec<(&'static str, &str)> {
    let mut texts = Vec::new();
    match &item.body {
        Body::Rule(rule) => {
            texts.push(("statement", rule.statement.as_str()));
            texts.extend(
                rule.applies_when
                    .as_deref()
                    .map(|text| ("applies-when", text)),
            );
            texts.extend(rule.except.as_deref().map(|text| ("except", text)));
            texts.extend(
                rule.explanation
                    .as_deref()
                    .map(|text| ("explanation", text)),
            );
            texts.push(("rationale", rule.rationale.as_str()));
            texts.extend(rule.examples.as_deref().map(|text| ("examples", text)));
        }
        Body::Definition { meaning, .. } => texts.push(("meaning", meaning.as_str())),
        Body::Principle {
            statement,
            explanation,
        } => {
            texts.push(("statement", statement.as_str()));
            texts.extend(explanation.as_deref().map(|text| ("explanation", text)));
        }
        Body::Group { purpose, .. } => {
            texts.extend(purpose.as_deref().map(|text| ("purpose", text)));
        }
    }
    texts.extend(item.reason.as_deref().map(|text| ("reason", text)));
    texts
}

/// Checks that the start page reaches every page source by links.
fn reachable(scans: &BTreeMap<&str, Scan>, findings: &mut BTreeSet<Finding>) {
    if !scans.contains_key(START) {
        findings.insert(Finding::file(
            &format!("{SOURCES}/{START}"),
            "the start page does not exist; every reading page is reached from it".to_owned(),
        ));
        return;
    }
    let mut reached = BTreeSet::from([START]);
    let mut open = vec![START];
    while let Some(name) = open.pop() {
        let targets = scans[name].links.iter().filter_map(|link| {
            let target = link.split('#').next().unwrap_or_default();
            let target = target.strip_prefix("./").unwrap_or(target);
            scans.get_key_value(target).map(|(name, _)| *name)
        });
        for target in targets {
            if reached.insert(target) {
                open.push(target);
            }
        }
    }
    for name in scans.keys().filter(|name| !reached.contains(*name)) {
        findings.insert(Finding::file(
            &format!("{SOURCES}/{name}"),
            "the start page does not reach this page by links".to_owned(),
        ));
    }
}

/// Where a text comes from, so that a finding about it names its place.
#[derive(Clone, Copy)]
enum Origin<'t> {
    /// A page source, whose lines can be counted.
    Source { path: &'t str, text: &'t str },
    /// A field of an item file.
    Field { path: &'t str, field: &'t str },
}

/// A change to a text: the range it replaces and what stands there instead.
enum Edit {
    /// Text within a line or a paragraph.
    Inline(String),
    /// Blocks, which stand apart from what comes before and after by one
    /// empty line.
    Blocks(String),
}

/// One page being built.
struct Page<'a> {
    items: &'a BTreeMap<Id, Item>,
    /// What leads from this page to the folder of the item pages.
    prefix: &'static str,
    findings: &'a mut BTreeSet<Finding>,
    /// The rules set in full on this page so far.
    placed: BTreeSet<Id>,
    /// Whether a heading went below the deepest level since this was last
    /// reset.
    too_deep: bool,
}

impl<'a> Page<'a> {
    fn new(
        items: &'a BTreeMap<Id, Item>,
        prefix: &'static str,
        findings: &'a mut BTreeSet<Finding>,
    ) -> Page<'a> {
        Page {
            items,
            prefix,
            findings,
            placed: BTreeSet::new(),
            too_deep: false,
        }
    }

    fn report(&mut self, origin: Origin<'_>, offset: usize, message: String) {
        let finding = match origin {
            Origin::Source { path, text } => {
                Finding::at(path, markdown::line(text, offset), message)
            }
            Origin::Field { path, field } => Finding::file(path, format!("`{field}`: {message}")),
        };
        self.findings.insert(finding);
    }

    /// The reading page built from the page source at `path`.
    fn source(&mut self, path: &str, text: &str, scan: &Scan) -> String {
        let origin = Origin::Source { path, text };
        let mut edits = self.references(scan, origin);
        for &offset in &scan.misplaced_standards {
            self.report(
                origin,
                offset,
                format!(
                    "`{STANDARDS}` stands on a line of its own, outside any paragraph, list, \
                     quote or other HTML block"
                ),
            );
        }
        for &offset in &scan.misplaced_long_forms {
            self.report(
                origin,
                offset,
                "a long form stands on a line of its own, outside any paragraph, list, quote or \
                 other HTML block"
                    .to_owned(),
            );
        }
        let mut after_long_form = false;
        for &(start, kind) in &scan.blocks {
            match kind {
                Block::LongForm => after_long_form = true,
                Block::Title | Block::Heading => after_long_form = false,
                Block::Html => {}
                Block::Paragraph | Block::Other | Block::Standards => {
                    if after_long_form {
                        self.report(
                            origin,
                            start,
                            "follows a long form and would read as part of the item set in \
                             there; give it a heading of its own"
                                .to_owned(),
                        );
                    }
                    after_long_form = false;
                }
            }
        }
        for long in &scan.long_forms {
            let start = long.range.start;
            let Some(label) = &long.label else {
                self.report(
                    origin,
                    start,
                    "is no long form as the model writes it: `<!-- item: R0042 -->`".to_owned(),
                );
                continue;
            };
            let Some(item) = self.known(label, origin, start) else {
                continue;
            };
            let above = scan
                .headings
                .iter()
                .rev()
                .find(|(at, _)| *at < start)
                .map_or(0, |(_, level)| *level);
            self.too_deep = false;
            let blocks = self.set_in(item, above + 1, &mut vec![item.id]);
            if self.too_deep {
                self.report(
                    origin,
                    start,
                    format!(
                        "sets {} in with headings below level {DEEPEST}; set it in under a \
                         higher heading",
                        item.id
                    ),
                );
            }
            edits.push((long.range.clone(), Edit::Blocks(blocks)));
        }
        for range in &scan.standards {
            edits.push((range.clone(), Edit::Blocks(self.standards())));
        }
        edits.sort_by_key(|(range, _)| range.start);
        splice(text, edits)
    }

    /// The edits that resolve every reference of `text`.
    fn references(&mut self, scan: &Scan, origin: Origin<'_>) -> Vec<(Range<usize>, Edit)> {
        let mut edits = Vec::new();
        for &offset in &scan.nested_references {
            self.report(
                origin,
                offset,
                "a reference stands inside the text of another link or of an image, where it \
                 cannot be a link of its own; take it out of that text"
                    .to_owned(),
            );
        }
        for reference in &scan.references {
            let start = reference.range.start;
            if reference.shape == Shape::Collapsed {
                self.report(
                    origin,
                    start,
                    format!(
                        "`[{0}][]` is no reference of the model; write `[{0}]` or \
                         `[some words][{0}]`",
                        reference.label
                    ),
                );
                continue;
            }
            let Some(item) = self.known(&reference.label, origin, start) else {
                continue;
            };
            let link = match &reference.shape {
                Shape::Words(words) => format!("[{words}]({}{}.md)", self.prefix, item.id),
                _ => self.link(item),
            };
            edits.push((reference.range.clone(), Edit::Inline(link)));
        }
        edits
    }

    /// The item that `label` names, or `None` with a finding when it names
    /// none.
    fn known(&mut self, label: &str, origin: Origin<'_>, offset: usize) -> Option<&'a Item> {
        let Some(id) = Id::parse(label) else {
            self.report(
                origin,
                offset,
                format!("`{label}` is not written as an identifier, such as `R0042`"),
            );
            return None;
        };
        let item = self.items.get(&id);
        if item.is_none() {
            self.report(
                origin,
                offset,
                format!("refers to {id}, which does not exist"),
            );
        }
        item
    }

    /// `text` with every reference resolved; `field` of `item` names where it
    /// comes from.
    fn text(&mut self, item: &Item, field: &str, text: &str) -> String {
        let origin = Origin::Field {
            path: &item.path,
            field,
        };
        let scan = markdown::scan(text);
        if !scan.long_forms.is_empty() || !scan.misplaced_long_forms.is_empty() {
            self.report(
                origin,
                0,
                "holds a long form; a long form stands only in a page source".to_owned(),
            );
        }
        if !scan.standards.is_empty() || !scan.misplaced_standards.is_empty() {
            self.report(
                origin,
                0,
                format!("holds `{STANDARDS}`, which belongs only in a page source"),
            );
        }
        for link in scan.links.iter().filter(|link| !absolute(link)) {
            self.report(
                origin,
                0,
                format!(
                    "links to `{link}`; a link in the text of an item is a reference or an \
                     absolute URL, since the item stands on pages in different folders"
                ),
            );
        }
        let edits = self.references(&scan, origin);
        splice(text, edits)
    }

    /// The list of every standard that an `active` or a `planned` rule
    /// adopts, sorted by title, each with the rules that adopt it.
    fn standards(&self) -> String {
        let mut adopted: BTreeMap<(&str, &str), Vec<String>> = BTreeMap::new();
        for item in self.items.values() {
            let Body::Rule(rule) = &item.body else {
                continue;
            };
            if item.status == Status::Retired {
                continue;
            }
            for standard in &rule.standards {
                adopted
                    .entry((&standard.title, &standard.url))
                    .or_default()
                    .push(format!("  - {}: {}", self.link(item), adoption(standard)));
            }
        }
        if adopted.is_empty() {
            return "No rule adopts a standard yet.".to_owned();
        }
        let list: Vec<String> = adopted
            .into_iter()
            .map(|((title, url), rules)| {
                format!("- {}\n{}", document(title, url), rules.join("\n"))
            })
            .collect();
        list.join("\n")
    }

    /// The short form of `item` resolved: its identifier and name, linked to
    /// its page.
    fn link(&self, item: &Item) -> String {
        format!(
            "[{} ({})]({}{}.md)",
            item.id, item.name, self.prefix, item.id
        )
    }

    /// The heading of `item` at `level`.
    fn heading(&mut self, level: u8, text: &str) -> String {
        if level > DEEPEST {
            self.too_deep = true;
        }
        format!("{} {text}", "#".repeat(usize::from(level)))
    }

    /// `item` set in at `level`, as its long form sets it. `stack` holds the
    /// groups being set in, to find a group that includes itself.
    fn set_in(&mut self, item: &'a Item, level: u8, stack: &mut Vec<Id>) -> String {
        if let Body::Rule(_) = item.body
            && !self.placed.insert(item.id)
        {
            let anchor = format!("{}-{}", item.id.to_string().to_lowercase(), item.name);
            let heading =
                self.heading(level, &format!("{} ({}), set in above", item.id, item.name));
            return format!(
                "{heading}\n\nIt stands in full at [{} ({})](#{anchor}).",
                item.id, item.name
            );
        }
        let mut blocks = vec![self.heading(level, &format!("{} ({})", item.id, item.name))];
        blocks.extend(self.first_text(item));
        blocks.push(self.fields(item));
        match &item.body {
            Body::Group { groups, rules, .. } => {
                for group in self.members(item, "groups", groups, stack) {
                    stack.push(group.id);
                    blocks.push(self.set_in(group, level + 1, stack));
                    stack.pop();
                }
                for rule in self.members(item, "rules", rules, stack) {
                    blocks.push(self.set_in(rule, level + 1, stack));
                }
            }
            _ => {
                for (title, field, text) in sections(item) {
                    blocks.push(self.heading(level + 1, title));
                    blocks.push(self.text(item, field, text));
                }
            }
        }
        join(&blocks)
    }

    /// The page of `item` itself, with its identifier and name as the
    /// top-level heading.
    fn item(&mut self, item: &'a Item) -> String {
        let Body::Group { groups, .. } = &item.body else {
            return self.set_in(item, 1, &mut vec![item.id]) + "\n";
        };
        let mut blocks = vec![self.heading(1, &format!("{} ({})", item.id, item.name))];
        blocks.extend(self.first_text(item));
        blocks.push(self.fields(item));
        let included: Vec<String> = self
            .members(item, "groups", groups, &[item.id])
            .into_iter()
            .map(|group| format!("- {}", self.link(group)))
            .collect();
        if !included.is_empty() {
            blocks.push("## Groups".to_owned());
            blocks.push(included.join("\n"));
        }
        let mut rules = Vec::new();
        self.resolve(item, &mut vec![item.id], &mut rules);
        if !rules.is_empty() {
            blocks.push("## Rules".to_owned());
            let list: Vec<String> = rules
                .into_iter()
                .map(|rule| format!("- {}", self.link(rule)))
                .collect();
            blocks.push(list.join("\n"));
        }
        join(&blocks) + "\n"
    }

    /// The rules `item` stands for, each once, in the order the long form
    /// sets them in, added to `rules`: a rule itself, or the resolved set of
    /// a group.
    fn resolve(&mut self, item: &'a Item, stack: &mut Vec<Id>, rules: &mut Vec<&'a Item>) {
        match &item.body {
            Body::Group {
                groups, rules: own, ..
            } => {
                for included in self.members(item, "groups", groups, stack) {
                    stack.push(included.id);
                    self.resolve(included, stack, rules);
                    stack.pop();
                }
                for rule in self.members(item, "rules", own, stack) {
                    self.resolve(rule, stack, rules);
                }
            }
            _ => {
                if !rules.iter().any(|known| known.id == item.id) {
                    rules.push(item);
                }
            }
        }
    }

    /// The items `ids` that `field` of `group` names, without those that do
    /// not exist and without a group already being set in, each with a
    /// finding.
    fn members(&mut self, group: &Item, field: &str, ids: &[Id], stack: &[Id]) -> Vec<&'a Item> {
        let mut members = Vec::new();
        for id in ids {
            let Some(member) = self.items.get(id) else {
                self.findings.insert(Finding::file(
                    &group.path,
                    format!("`{field}` names {id}, which does not exist"),
                ));
                continue;
            };
            if stack.contains(id) {
                self.findings.insert(Finding::file(
                    &group.path,
                    format!(
                        "`{field}` names {id}, which includes {} again; a group cannot include \
                         itself",
                        group.id
                    ),
                ));
                continue;
            }
            members.push(member);
        }
        members
    }

    /// The text that follows the heading of `item`: the statement of a rule
    /// or a principle, the term and meaning of a definition, the purpose of a
    /// group.
    fn first_text(&mut self, item: &Item) -> Option<String> {
        match &item.body {
            Body::Rule(rule) => Some(self.text(item, "statement", &rule.statement)),
            Body::Principle { statement, .. } => Some(self.text(item, "statement", statement)),
            Body::Definition { term, meaning } => Some(format!(
                "**{term}**: {}",
                self.text(item, "meaning", meaning)
            )),
            Body::Group { purpose, .. } => purpose
                .as_deref()
                .map(|purpose| self.text(item, "purpose", purpose)),
        }
    }

    /// Every other field `item` sets, as a list in the order the README
    /// names them.
    fn fields(&mut self, item: &Item) -> String {
        let mut lines = Vec::new();
        if let Body::Rule(rule) = &item.body {
            lines.push(code("level", rule.level.word()));
        }
        lines.push(code("status", item.status.word()));
        if let Some(reason) = &item.reason {
            let reason = self.text(item, "reason", reason);
            lines.push(entry("reason", &reason));
        }
        if let Some(id) = item.replaced_by {
            let origin = Origin::Field {
                path: &item.path,
                field: "replaced-by",
            };
            if let Some(replacement) = self.known(&id.to_string(), origin, 0) {
                lines.push(entry("replaced-by", &self.link(replacement)));
            }
        }
        if let Body::Rule(rule) = &item.body {
            self.rule_fields(item, rule, &mut lines);
        }
        // One value over several paragraphs makes the list loose, and a loose
        // list keeps an empty line between all of its items.
        let separator = if lines.iter().any(|line| line.contains("\n\n")) {
            "\n\n"
        } else {
            "\n"
        };
        lines.join(separator)
    }

    fn rule_fields(&mut self, item: &Item, rule: &Rule, lines: &mut Vec<String>) {
        lines.push(code("addressee", rule.addressee.word()));
        if !rule.languages.is_empty() {
            lines.push(codes("languages", &rule.languages));
        }
        if !rule.repositories.is_empty() {
            lines.push(codes("repositories", &rule.repositories));
        }
        if let Some(text) = &rule.applies_when {
            let text = self.text(item, "applies-when", text);
            lines.push(entry("applies-when", &text));
        }
        if let Some(text) = &rule.except {
            let text = self.text(item, "except", text);
            lines.push(entry("except", &text));
        }
        let mut overridden = Vec::new();
        for id in &rule.overrides {
            let origin = Origin::Field {
                path: &item.path,
                field: "overrides",
            };
            if let Some(general) = self.known(&id.to_string(), origin, 0) {
                overridden.push(self.link(general));
            }
        }
        if !overridden.is_empty() {
            lines.push(entry("overrides", &overridden.join(", ")));
        }
        let overriding: Vec<String> = self
            .items
            .values()
            .filter(|other| {
                other.status != Status::Retired
                    && matches!(&other.body, Body::Rule(special) if special.overrides.contains(&item.id))
            })
            .map(|special| self.link(special))
            .collect();
        if !overriding.is_empty() {
            lines.push(format!("- Overridden by: {}", overriding.join(", ")));
        }
        lines.push(code("existing", rule.existing.word()));
        lines.push(codes("enforced-by", &rule.enforced_by));
        let mut principles = Vec::new();
        for id in &rule.principles {
            let origin = Origin::Field {
                path: &item.path,
                field: "principles",
            };
            if let Some(principle) = self.known(&id.to_string(), origin, 0) {
                principles.push(self.link(principle));
            }
        }
        if !principles.is_empty() {
            lines.push(entry("principles", &principles.join(", ")));
        }
        if !rule.standards.is_empty() {
            let standards: Vec<String> = rule
                .standards
                .iter()
                .map(|standard| {
                    format!(
                        "{}, {}",
                        document(&standard.title, &standard.url),
                        adoption(standard)
                    )
                })
                .collect();
            lines.push(entry("standards", &standards.join("; ")));
        }
        if let Some(next) = &rule.next {
            let mut parts = vec![format!("from `{}`", next.from)];
            parts.extend(
                next.level
                    .map(|level| format!("`level`: `{}`", level.word())),
            );
            parts.extend(
                next.existing
                    .map(|existing| format!("`existing`: `{}`", existing.word())),
            );
            lines.push(entry("next", &parts.join(", ")));
        }
    }
}

/// The sections of a rule or a principle under headings of their own.
fn sections(item: &Item) -> Vec<(&'static str, &'static str, &str)> {
    let mut sections = Vec::new();
    let (explanation, rationale, examples) = match &item.body {
        Body::Rule(rule) => (
            rule.explanation.as_deref(),
            Some(rule.rationale.as_str()),
            rule.examples.as_deref(),
        ),
        Body::Principle { explanation, .. } => (explanation.as_deref(), None, None),
        Body::Definition { .. } | Body::Group { .. } => (None, None, None),
    };
    sections.extend(explanation.map(|text| ("Explanation", "explanation", text)));
    sections.extend(rationale.map(|text| ("Rationale", "rationale", text)));
    sections.extend(examples.map(|text| ("Examples", "examples", text)));
    sections
}

/// What a rule adopts of a standard: the part, then the version or the day
/// it was read.
fn adoption(standard: &Standard) -> String {
    let state = match &standard.state {
        State::Version(version) => format!("version {}", plain(version)),
        State::Accessed(day) => format!("read on {}", plain(day)),
    };
    match &standard.part {
        Some(part) => format!("{}, {state}", plain(part)),
        None => state,
    }
}

/// The title of a document linked to its address. The schema keeps out of
/// an address whatever could end the link early or read as a character
/// reference, so it stands as written.
fn document(title: &str, url: &str) -> String {
    format!("[{}]({url})", plain(title))
}

/// `value` as Markdown that shows it as written: every character that could
/// start Markdown of its own, end a link early or make an address a link of
/// its own stands escaped, and so does the dot after `www`.
fn plain(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        let after_www = character == '.' && escaped.to_ascii_lowercase().ends_with("www");
        if after_www || "\\`*_[]()<>!|&~#:@".contains(character) {
            escaped.push('\\');
        }
        escaped.push(character);
    }
    escaped
}

/// Whether a link leads outside the repository, so that it holds on every
/// page alike.
fn absolute(link: &str) -> bool {
    link.contains("://") || link.starts_with("mailto:")
}

/// A field whose value is written as code.
fn code(field: &str, value: &str) -> String {
    entry(field, &format!("`{value}`"))
}

/// A field whose values are written as code, one after the other.
fn codes(field: &str, values: &[String]) -> String {
    let values: Vec<String> = values.iter().map(|value| format!("`{value}`")).collect();
    entry(field, &values.join(", "))
}

/// A field of the list under an item; a value over several lines keeps them
/// inside the list item.
fn entry(field: &str, value: &str) -> String {
    let value = value
        .lines()
        .enumerate()
        .map(|(index, line)| {
            if index == 0 || line.is_empty() {
                line.to_owned()
            } else {
                format!("  {line}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    format!("- `{field}`: {value}")
}

/// Blocks separated by one empty line.
fn join(blocks: &[String]) -> String {
    blocks
        .iter()
        .map(|block| block.trim_end())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// `text` with the edits applied. A block replaces its range and stands apart
/// from the text around it by exactly one empty line; the result ends with
/// one line break.
fn splice(text: &str, edits: Vec<(Range<usize>, Edit)>) -> String {
    let mut out = String::new();
    let mut at = 0;
    for (range, edit) in edits {
        out.push_str(&text[at..range.start]);
        at = range.end;
        match edit {
            Edit::Inline(inline) => out.push_str(&inline),
            Edit::Blocks(blocks) => {
                out.truncate(out.trim_end_matches('\n').len());
                if !out.is_empty() {
                    out.push_str("\n\n");
                }
                out.push_str(blocks.trim_end());
                out.push_str("\n\n");
                at = text.len() - text[at..].trim_start_matches('\n').len();
            }
        }
    }
    out.push_str(&text[at..]);
    format!("{}\n", out.trim_end_matches('\n'))
}
