//! An item as its file holds it: a rule, a definition, a principle or a group.
//!
//! Whether a file matches the schema of its kind is judged by the YAML check of
//! the central pipeline, which holds every item file against the schema the
//! declaration assigns to its folder. This module reads only the fields the
//! generator needs and repeats none of the schemas' rules: a field it does not
//! know is left alone, and a file it cannot read is a finding that points to
//! that check.

use crate::id::{Id, Kind};
use serde::Deserialize;
use serde_json::Value;
use yaml_rust2::{Yaml, YamlLoader};

/// The fields every item has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    /// The identifier, taken from the file name.
    pub id: Id,
    /// The path of the file, relative to the repository root.
    pub path: String,
    /// The speaking name.
    pub name: String,
    /// Whether the item is planned, active or retired.
    pub status: Status,
    /// Why a retired item was retired.
    pub reason: Option<String>,
    /// The item that took the place of a retired one.
    pub replaced_by: Option<Id>,
    /// What only this kind has.
    pub body: Body,
}

/// What an item has beyond the fields every item has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Body {
    /// The fields of a rule.
    Rule(Box<Rule>),
    /// A term and its meaning.
    Definition {
        /// The term as it is written.
        term: String,
        /// What the term means, as Markdown.
        meaning: String,
    },
    /// A principle.
    Principle {
        /// The principle as one sentence.
        statement: String,
        /// How to read it, as Markdown.
        explanation: Option<String>,
    },
    /// A named set of rules.
    Group {
        /// The rules the group names itself.
        rules: Vec<Id>,
        /// The groups whose rules it includes.
        groups: Vec<Id>,
        /// What the set is for, as Markdown.
        purpose: Option<String>,
    },
}

/// The fields of a rule beyond those every item has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    /// The rule as one sentence.
    pub statement: String,
    /// How strongly it binds.
    pub level: Level,
    /// Whom it addresses.
    pub addressee: Addressee,
    /// The languages it is limited to; empty for every language.
    pub languages: Vec<String>,
    /// The places in the tree of repositories it holds from; empty for
    /// everywhere.
    pub repositories: Vec<String>,
    /// The condition under which it holds.
    pub applies_when: Option<String>,
    /// The exception to it.
    pub except: Option<String>,
    /// The more general rules it takes the place of where it applies.
    pub overrides: Vec<Id>,
    /// What holds for what was there before it.
    pub existing: Existing,
    /// Who or what enforces it.
    pub enforced_by: Vec<String>,
    /// The principles it is built on.
    pub principles: Vec<Id>,
    /// The external standards it adopts.
    pub standards: Vec<Standard>,
    /// An announced stricter step.
    pub next: Option<Next>,
    /// How to read and apply the statement, as Markdown.
    pub explanation: Option<String>,
    /// What the rule prevents or secures, as Markdown.
    pub rationale: String,
    /// Examples, as Markdown.
    pub examples: Option<String>,
}

/// An announced stricter step of a rule.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Next {
    /// The version from which the step holds.
    pub from: String,
    /// The level from that version on.
    pub level: Option<Level>,
    /// What holds for what exists from that version on.
    pub existing: Option<Existing>,
}

/// An external standard a rule adopts: a part of a document in one state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Standard {
    /// The name of the document.
    pub title: String,
    /// Its address.
    pub url: String,
    /// The part that is meant; `None` for the whole document.
    pub part: Option<String>,
    /// The state of the document that binds.
    pub state: State,
}

/// The state of a document that a rule adopts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    /// The version or edition the document names.
    Version(String),
    /// The day the document, which has no versions, was read, as
    /// `YYYY-MM-DD`.
    Accessed(String),
}

/// Whether an item is in force.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Status {
    /// Published and citable, binds nobody yet.
    Planned,
    /// In force.
    Active,
    /// No longer in force; the file stays.
    Retired,
}

/// How strongly a rule binds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Level {
    /// A deviation needs the deviation process.
    Required,
    /// A deviation needs a reason.
    Recommended,
    /// States that something is allowed.
    Permitted,
}

/// Whom a rule addresses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Addressee {
    /// A single change.
    Change,
    /// A repository.
    Repository,
    /// The organization.
    Organization,
}

/// What holds for what was there before a rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Existing {
    /// Nothing.
    Exempt,
    /// Brought in line when it is touched anyway.
    OnTouch,
    /// Brought in line.
    Required,
}

impl Status {
    /// The value as the file writes it.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Status::Planned => "planned",
            Status::Active => "active",
            Status::Retired => "retired",
        }
    }
}

impl Level {
    /// The value as the file writes it.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Level::Required => "required",
            Level::Recommended => "recommended",
            Level::Permitted => "permitted",
        }
    }
}

impl Addressee {
    /// The value as the file writes it.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Addressee::Change => "change",
            Addressee::Repository => "repository",
            Addressee::Organization => "organization",
        }
    }
}

impl Existing {
    /// The value as the file writes it.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Existing::Exempt => "exempt",
            Existing::OnTouch => "on-touch",
            Existing::Required => "required",
        }
    }
}

/// The fields every kind shares, as the file writes them.
#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct Common {
    name: String,
    status: Status,
    reason: Option<String>,
    replaced_by: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct RuleFile {
    #[serde(flatten)]
    common: Common,
    statement: String,
    level: Level,
    addressee: Addressee,
    #[serde(default)]
    languages: Vec<String>,
    #[serde(default)]
    repositories: Vec<String>,
    applies_when: Option<String>,
    except: Option<String>,
    #[serde(default)]
    overrides: Vec<String>,
    existing: Existing,
    enforced_by: Vec<String>,
    #[serde(default)]
    principles: Vec<String>,
    #[serde(default)]
    standards: Vec<StandardFile>,
    next: Option<Next>,
    explanation: Option<String>,
    rationale: String,
    examples: Option<String>,
}

#[derive(Deserialize)]
struct StandardFile {
    title: String,
    url: String,
    part: Option<String>,
    version: Option<String>,
    accessed: Option<String>,
}

#[derive(Deserialize)]
struct DefinitionFile {
    #[serde(flatten)]
    common: Common,
    term: String,
    meaning: String,
}

#[derive(Deserialize)]
struct PrincipleFile {
    #[serde(flatten)]
    common: Common,
    statement: String,
    explanation: Option<String>,
}

#[derive(Deserialize)]
struct GroupFile {
    #[serde(flatten)]
    common: Common,
    #[serde(default)]
    rules: Vec<String>,
    #[serde(default)]
    groups: Vec<String>,
    purpose: Option<String>,
}

/// Reads the item `id` from the text of its file at `path`. The error says
/// why the file does not read as an item of its kind.
///
/// # Errors
///
/// When the text is no YAML, when a field the generator needs is missing or
/// has another type, or when a field that names an item holds no identifier
/// of the kind it has to name.
pub fn read(id: Id, path: &str, text: &str) -> Result<Item, String> {
    let documents =
        YamlLoader::load_from_str(text).map_err(|error| format!("it is no valid YAML: {error}"))?;
    let value = documents.first().map_or(Value::Null, json);
    let unreadable = |error: serde_json::Error| {
        format!(
            "it does not read as a {}: {error}; the schema of its kind says what it must hold",
            id.kind().word()
        )
    };
    let (common, body) = match id.kind() {
        Kind::Rule => {
            let file = RuleFile::deserialize(value).map_err(unreadable)?;
            let rule = Rule {
                statement: file.statement,
                level: file.level,
                addressee: file.addressee,
                languages: file.languages,
                repositories: file.repositories,
                applies_when: file.applies_when,
                except: file.except,
                overrides: ids(&file.overrides, Kind::Rule, "overrides")?,
                existing: file.existing,
                enforced_by: file.enforced_by,
                principles: ids(&file.principles, Kind::Principle, "principles")?,
                standards: file
                    .standards
                    .into_iter()
                    .map(standard)
                    .collect::<Result<_, _>>()?,
                next: file.next,
                explanation: file.explanation,
                rationale: file.rationale,
                examples: file.examples,
            };
            (file.common, Body::Rule(Box::new(rule)))
        }
        Kind::Definition => {
            let file = DefinitionFile::deserialize(value).map_err(unreadable)?;
            let body = Body::Definition {
                term: file.term,
                meaning: file.meaning,
            };
            (file.common, body)
        }
        Kind::Principle => {
            let file = PrincipleFile::deserialize(value).map_err(unreadable)?;
            let body = Body::Principle {
                statement: file.statement,
                explanation: file.explanation,
            };
            (file.common, body)
        }
        Kind::Group => {
            let file = GroupFile::deserialize(value).map_err(unreadable)?;
            let body = Body::Group {
                rules: ids(&file.rules, Kind::Rule, "rules")?,
                groups: ids(&file.groups, Kind::Group, "groups")?,
                purpose: file.purpose,
            };
            (file.common, body)
        }
    };
    let replaced_by = common
        .replaced_by
        .map(|text| identifier(&text, id.kind(), "replaced-by"))
        .transpose()?;
    Ok(Item {
        id,
        path: path.to_owned(),
        name: common.name,
        status: common.status,
        reason: common.reason,
        replaced_by,
        body,
    })
}

/// An entry of `standards` as the model holds it: with exactly one of
/// `version` and `accessed`.
fn standard(file: StandardFile) -> Result<Standard, String> {
    let state = match (file.version, file.accessed) {
        (Some(version), None) => State::Version(version),
        (None, Some(accessed)) => State::Accessed(accessed),
        (version, _) => {
            let which = if version.is_some() {
                "both `version` and `accessed`"
            } else {
                "neither `version` nor `accessed`"
            };
            return Err(format!(
                "the entry of `standards` for {} has {which}; give `version` where the \
                 document has one, and `accessed` only where it has none",
                file.url
            ));
        }
    };
    Ok(Standard {
        title: file.title,
        url: file.url,
        part: file.part,
        state,
    })
}

/// The identifiers a list field names, each of `kind`.
fn ids(texts: &[String], kind: Kind, field: &str) -> Result<Vec<Id>, String> {
    texts
        .iter()
        .map(|text| identifier(text, kind, field))
        .collect()
}

/// The identifier `text`, which `field` holds and which has to be of `kind`.
fn identifier(text: &str, kind: Kind, field: &str) -> Result<Id, String> {
    Id::parse(text)
        .filter(|id| id.kind() == kind)
        .ok_or_else(|| {
            format!(
                "`{field}` holds `{text}`, which is no identifier of a {}",
                kind.word()
            )
        })
}

/// The YAML value as JSON, so that serde can read it into its type. Only what
/// an item file holds is carried over: mappings with text keys, lists and
/// text. Any other value becomes `null`, which serde then names as the wrong
/// type for a field that needs text.
fn json(yaml: &Yaml) -> Value {
    match yaml {
        Yaml::Hash(hash) => Value::Object(
            hash.iter()
                .filter_map(|(key, value)| Some((key.as_str()?.to_owned(), json(value))))
                .collect(),
        ),
        Yaml::Array(items) => Value::Array(items.iter().map(json).collect()),
        Yaml::String(text) => Value::String(text.clone()),
        _ => Value::Null,
    }
}
