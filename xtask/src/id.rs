//! The identifier of an item: a letter that names its kind and a running
//! number, such as `R0042`.

use std::fmt;

/// The kind of an item. It decides the letter of the identifier, the folder
/// of the file and the fields the file holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    /// One requirement that can be followed or violated.
    Rule,
    /// One term and its meaning.
    Definition,
    /// What rules are built on.
    Principle,
    /// A named set of rules.
    Group,
}

impl Kind {
    /// Every kind, in the order the README names them.
    pub const ALL: [Kind; 4] = [Kind::Rule, Kind::Definition, Kind::Principle, Kind::Group];

    /// The letter that starts an identifier of this kind.
    #[must_use]
    pub fn letter(self) -> char {
        match self {
            Kind::Rule => 'R',
            Kind::Definition => 'D',
            Kind::Principle => 'P',
            Kind::Group => 'G',
        }
    }

    /// The folder that holds the files of this kind.
    #[must_use]
    pub fn folder(self) -> &'static str {
        match self {
            Kind::Rule => "rules",
            Kind::Definition => "definitions",
            Kind::Principle => "principles",
            Kind::Group => "groups",
        }
    }

    /// The kind whose identifiers start with `letter`.
    #[must_use]
    pub fn from_letter(letter: char) -> Option<Kind> {
        Kind::ALL.into_iter().find(|kind| kind.letter() == letter)
    }

    /// The kind as a word, for messages.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Kind::Rule => "rule",
            Kind::Definition => "definition",
            Kind::Principle => "principle",
            Kind::Group => "group",
        }
    }
}

/// The identifier of an item. It can only be built from its written form, and
/// only from the one form that is valid: four digits from `0001`, a fifth digit
/// only after `9999`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Id {
    kind: Kind,
    number: u32,
}

impl Id {
    /// Reads an identifier as it is written. `None` when `text` is not exactly
    /// one valid identifier.
    #[must_use]
    pub fn parse(text: &str) -> Option<Id> {
        let mut chars = text.chars();
        let kind = Kind::from_letter(chars.next()?)?;
        let digits = chars.as_str();
        if digits.len() < 4 || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        let number = digits.parse::<u32>().ok().filter(|number| *number > 0)?;
        let id = Id { kind, number };
        (id.to_string() == text).then_some(id)
    }

    /// The kind of the item.
    #[must_use]
    pub fn kind(self) -> Kind {
        self.kind
    }
}

impl fmt::Display for Id {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}{:04}", self.kind.letter(), self.number)
    }
}
