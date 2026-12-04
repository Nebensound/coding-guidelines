//! What the model demands of rules that no schema can say: how a rule that
//! overrides another relates to it, and what the entries of `standards` hold
//! beyond their form.
//!
//! A rule named in `overrides` that does not exist is found where the page of
//! the rule links it, as for every other identifier a field names; the checks
//! here leave such a name alone.

use crate::finding::Finding;
use crate::id::Id;
use crate::item::{Body, Item, Rule, State, Status};
use std::collections::{BTreeMap, BTreeSet};

/// Every finding about the rules among `items`.
#[must_use]
pub fn check(items: &BTreeMap<Id, Item>) -> Vec<Finding> {
    let rules: BTreeMap<Id, (&Item, &Rule)> = items
        .values()
        .filter_map(|item| match &item.body {
            Body::Rule(rule) => Some((item.id, (item, &**rule))),
            _ => None,
        })
        .collect();
    let mut findings = Vec::new();
    for &(item, rule) in rules.values() {
        let mut report = |message: String| findings.push(Finding::file(&item.path, message));
        for &id in &rule.overrides {
            if id == item.id {
                report(format!(
                    "`overrides` names {id}, the rule itself; a rule overrides only other rules"
                ));
            } else if let Some(&(general, general_rule)) = rules.get(&id) {
                for message in relation(item, rule, general, general_rule) {
                    report(message);
                }
            }
        }
        if let Some(path) = cycle(&rules, item.id) {
            let chain: Vec<String> = path
                .iter()
                .chain([&item.id])
                .map(ToString::to_string)
                .collect();
            report(format!(
                "`overrides` leads back to the rule itself: {} overrides {}; a rule cannot \
                 override itself through others",
                item.id,
                chain.join(", which overrides ")
            ));
        }
        let mut entries = BTreeSet::new();
        for standard in &rule.standards {
            if let State::Accessed(day) = &standard.state
                && !calendar_day(day)
            {
                report(format!(
                    "`standards`: the entry for {} has `accessed` `{day}`, which is no day of \
                     the calendar",
                    standard.url
                ));
            }
            if !entries.insert((&standard.url, &standard.part)) {
                let part = standard
                    .part
                    .as_deref()
                    .map_or("the whole document".to_owned(), |part| {
                        format!("the part `{part}`")
                    });
                report(format!(
                    "`standards` names {} for {part} twice; one entry says what the rule \
                     adopts of it",
                    standard.url
                ));
            }
        }
    }
    findings
}

/// What breaks the model in `special` overriding `general`.
fn relation(special: &Item, rule: &Rule, general: &Item, general_rule: &Rule) -> Vec<String> {
    let id = general.id;
    let mut messages = Vec::new();
    if special.status == Status::Active && general.status == Status::Retired {
        messages.push(format!(
            "`overrides` names {id}, which is retired; an active rule overrides only a rule \
             that is not"
        ));
    }
    if rule.addressee != general_rule.addressee {
        messages.push(format!(
            "`overrides` names {id}, whose `addressee` is `{}`, not `{}`; a rule overrides only \
             a rule with the same addressee",
            general_rule.addressee.word(),
            rule.addressee.word()
        ));
    }
    let languages = within(&rule.languages, &general_rule.languages);
    if !languages {
        messages.push(format!(
            "`overrides` names {id}, but its `languages` are not among those of {id}; a rule \
             that overrides another is not wider than it"
        ));
    }
    let (places, general_places) = (
        places(&rule.repositories),
        places(&general_rule.repositories),
    );
    let repositories = places.is_subset(&general_places);
    if !repositories {
        messages.push(format!(
            "`overrides` names {id}, but its `repositories` reach places those of {id} do not; \
             a rule that overrides another is not wider than it"
        ));
    }
    let condition = rule.applies_when.as_deref().map(str::trim);
    let general_condition = general_rule.applies_when.as_deref().map(str::trim);
    let conditions = match (condition, general_condition) {
        (None, Some(_)) => Some(format!(
            "`overrides` names {id}, which has an `applies-when`, but carries none; a rule \
             without a condition is wider than one with a condition"
        )),
        (Some(own), Some(other)) if own == other => Some(format!(
            "`overrides` names {id}, whose `applies-when` is the same as its own; a rule that \
             overrides another sets a condition of its own"
        )),
        _ => None,
    };
    let narrower = !within(&general_rule.languages, &rule.languages)
        || !general_places.is_subset(&places)
        || condition.is_some() && condition != general_condition;
    let fits = languages && repositories && conditions.is_none();
    messages.extend(conditions);
    if fits && !narrower {
        messages.push(format!(
            "`overrides` names {id} but is narrower by neither `languages`, `repositories` nor \
             `applies-when`; a rule that takes the place of another everywhere retires it with \
             `replaced-by`"
        ));
    }
    messages
}

/// Whether the languages `inner` are among `outer`. An empty list means every
/// language.
fn within(inner: &[String], outer: &[String]) -> bool {
    outer.is_empty() || !inner.is_empty() && inner.iter().all(|value| outer.contains(value))
}

/// The places a rule holds in by its `repositories`, out of `foreign`,
/// `public`, `internal` and `customer`, as the README's "Where a rule holds"
/// draws the tree: a node stands for itself and everything below it, and an
/// empty list for all four. A value the tree does not hold stands for itself.
fn places(nodes: &[String]) -> BTreeSet<&str> {
    if nodes.is_empty() {
        return ["foreign", "public", "internal", "customer"].into();
    }
    nodes.iter().flat_map(|node| below(node)).collect()
}

/// The places the node `node` stands for.
fn below(node: &str) -> Vec<&str> {
    match node {
        "own" => vec!["public", "internal", "customer"],
        "internal" => vec!["internal", "customer"],
        other => vec![other],
    }
}

/// The rules that lead from `start` through `overrides` back to it, in order,
/// without `start` itself; `None` when none do. A rule that names itself is
/// found on its own and is not followed.
fn cycle(rules: &BTreeMap<Id, (&Item, &Rule)>, start: Id) -> Option<Vec<Id>> {
    let mut seen = BTreeSet::new();
    let mut path = Vec::new();
    search(rules, start, start, &mut seen, &mut path).then_some(path)
}

fn search(
    rules: &BTreeMap<Id, (&Item, &Rule)>,
    start: Id,
    at: Id,
    seen: &mut BTreeSet<Id>,
    path: &mut Vec<Id>,
) -> bool {
    let named = rules.get(&at).map_or(&[][..], |(_, rule)| &rule.overrides);
    for &next in named.iter().filter(|next| **next != at) {
        if next == start {
            return true;
        }
        if seen.insert(next) {
            path.push(next);
            if search(rules, start, next, seen, path) {
                return true;
            }
            path.pop();
        }
    }
    false
}

/// Whether `text` is a day of the calendar written as `YYYY-MM-DD`.
fn calendar_day(text: &str) -> bool {
    let bytes = text.as_bytes();
    let form = bytes.len() == 10
        && bytes.iter().enumerate().all(|(index, byte)| {
            if index == 4 || index == 7 {
                *byte == b'-'
            } else {
                byte.is_ascii_digit()
            }
        });
    if !form {
        return false;
    }
    let number = |digits: &str| {
        digits
            .bytes()
            .fold(0_u32, |number, digit| number * 10 + u32::from(digit - b'0'))
    };
    let (year, month, day) = (number(&text[..4]), number(&text[5..7]), number(&text[8..]));
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => 0,
    };
    (1..=days).contains(&day)
}
