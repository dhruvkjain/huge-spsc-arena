use std::fmt;
use std::io;

/// Errors returned by the arena.
#[derive(Debug)]
pub enum ArenaError {
    /// The operating system refused a mapping or syscall.
    Io(io::Error),
    /// The current platform does not support the requested operation.
    Unsupported(&'static str),
    /// An internal invariant or user-supplied configuration was invalid.
    Invariant(&'static str),
}

impl fmt::Display for ArenaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(err) => write!(f, "arena I/O error: {err}"),
            Self::Unsupported(what) => write!(f, "unsupported on this platform: {what}"),
            Self::Invariant(what) => write!(f, "arena invariant violated: {what}"),
        }
    }
}

impl std::error::Error for ArenaError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<io::Error> for ArenaError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

/// Convenience alias used throughout the crate.
pub type Result<T> = std::result::Result<T, ArenaError>;
