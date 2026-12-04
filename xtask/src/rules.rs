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
    let languages = within(&rule.languages, &general_rule.languages, same);
    if !languages {
        messages.push(format!(
            "`overrides` names {id}, but its `languages` are not among those of {id}; a rule \
             that overrides another is not wider than it"
        ));
    }
    let repositories = within(&rule.repositories, &general_rule.repositories, at_or_below);
    if !repositories {
        messages.push(format!(
            "`overrides` names {id}, but a node of its `repositories` is neither a node of {id} \
             nor below one; a rule that overrides another is not wider than it"
        ));
    }
    let same_reach = within(&general_rule.languages, &rule.languages, same)
        && within(&general_rule.repositories, &rule.repositories, at_or_below)
        && rule.applies_when.is_none();
    if languages && repositories && same_reach {
        messages.push(format!(
            "`overrides` names {id} but is narrower by neither `languages`, `repositories` nor \
             `applies-when`; a rule that takes the place of another everywhere retires it with \
             `replaced-by`"
        ));
    }
    messages
}

/// Whether the values `inner` hold nowhere `outer` does not: each lies at or
/// below one of `outer` by `fits`. An empty list holds everywhere.
fn within(inner: &[String], outer: &[String], fits: fn(&str, &str) -> bool) -> bool {
    outer.is_empty()
        || !inner.is_empty()
            && inner
                .iter()
                .all(|value| outer.iter().any(|bound| fits(value, bound)))
}

/// Whether two languages are the same.
fn same(language: &str, bound: &str) -> bool {
    language == bound
}

/// Whether the node `node` of the tree of repositories is `bound` or lies
/// below it.
fn at_or_below(node: &str, bound: &str) -> bool {
    let mut at = Some(node);
    while let Some(current) = at {
        if current == bound {
            return true;
        }
        at = above(current);
    }
    false
}

/// The node right above `node` in the tree of repositories, as the README's
/// "Where a rule holds" draws it; `None` below everywhere, which no value
/// names, and for a value the tree does not hold.
fn above(node: &str) -> Option<&'static str> {
    match node {
        "public" | "internal" => Some("own"),
        "customer" => Some("internal"),
        _ => None,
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
