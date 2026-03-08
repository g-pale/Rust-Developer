use std::fmt;

// @req AR-SAFE-001
#[derive(Debug, Clone)]
pub enum DomainError {
    ConfigNotFound(String),
    ConfigParseError(String),
    IoError(String),
}

impl fmt::Display for DomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ConfigNotFound(msg) => write!(f, "Configuration Not Found: {}", msg),
            Self::ConfigParseError(msg) => write!(f, "Configuration Parse Error: {}", msg),
            Self::IoError(msg) => write!(f, "IO Error: {}", msg),
        }
    }
}
