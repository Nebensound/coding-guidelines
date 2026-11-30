//! What a task has to say about the repository, and why it could not look.

use std::fmt;
use std::io;
use std::path::PathBuf;

/// Something in the repository that breaks the model. Findings are ordered by
/// file, then line, then message, so that a list of them reads the same on
/// every run.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    /// The file, relative to the repository root, with `/` between folders.
    pub path: String,
    /// The line in that file, counted from one, where one can be named.
    pub line: Option<usize>,
    /// What is wrong.
    pub message: String,
}

impl Finding {
    /// A finding about a whole file.
    #[must_use]
    pub fn file(path: &str, message: String) -> Finding {
        Finding {
            path: path.to_owned(),
            line: None,
            message,
        }
    }

    /// A finding at a line of a file.
    #[must_use]
    pub fn at(path: &str, line: usize, message: String) -> Finding {
        Finding {
            path: path.to_owned(),
            line: Some(line),
            message,
        }
    }
}

impl fmt::Display for Finding {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line {
            Some(line) => write!(formatter, "{}:{line}: {}", self.path, self.message),
            None => write!(formatter, "{}: {}", self.path, self.message),
        }
    }
}

/// A file or folder that could not be read or written, so that the task could
/// not do its work.
#[derive(Debug)]
pub struct Error {
    /// What was to be done.
    pub action: &'static str,
    /// The path it was to be done with.
    pub path: PathBuf,
    /// Why it failed.
    pub source: io::Error,
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "cannot {} {}: {}",
            self.action,
            self.path.display(),
            self.source
        )
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}
