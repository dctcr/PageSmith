use std::fmt;

pub type Result<T> = std::result::Result<T, PageSmithError>;

#[derive(Debug)]
pub enum PageSmithError {
    Io(std::io::Error),

    Lex(String),
    Parse(String),
    Planning(String),
    Execution(String),

    UnknownTable(String),
    UnknownColumn(String),
    DuplicateTable(String),
    DuplicateColumn(String),

    TypeMismatch {
        column: String,
        expected: String,
        actual: String,
    },

    Storage(String),
    Catalog(String),
}

impl From<std::io::Error> for PageSmithError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}

impl fmt::Display for PageSmithError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(err) => write!(f, "I/O error: {}", err),
            Self::Lex(msg) => write!(f, "lexer error: {}", msg),
            Self::Parse(msg) => write!(f, "larse error: {}", msg),
            Self::Planning(msg) => write!(f, "planning error: {}", msg),
            Self::Execution(msg) => write!(f, "execution error: {}", msg),

            Self::UnknownTable(name) => write!(f, "unknown table: {}", name),
            Self::UnknownColumn(name) => write!(f, "unknown column: {}", name),
            Self::DuplicateTable(name) => write!(f, "duplicate table: {}", name),
            Self::DuplicateColumn(name) => write!(f, "duplicate column: {}", name),

            Self::TypeMismatch {
                column,
                expected,
                actual,
            } => write!(
                f,
                "type mismatch for column '{}': expected {}, got {}",
                column, expected, actual
            ),

            Self::Storage(msg) => write!(f, "storage error: {}", msg),
            Self::Catalog(msg) => write!(f, "catalog error: {}", msg), 
        }
    }
}

impl std::error::Error for PageSmithError {}