use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::path::PathBuf;

#[derive(Debug)]
pub enum SsgError {
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    Yaml {
        path: PathBuf,
        source: yaml_serde::Error,
    },
    Frontmatter {
        path: PathBuf,
        reason: &'static str,
    },
    Markdown {
        path: PathBuf,
        reason: String,
    },
}

impl Display for SsgError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            SsgError::Io { path, source } => {
                write!(f, "{}: I/O error: {}", path.display(), source)
            }
            SsgError::Yaml { path, source } => {
                write!(f, "{}: invalid YAML: {}", path.display(), source)
            }
            SsgError::Frontmatter { path, reason } => {
                write!(f, "{}: bad frontmatter: {}", path.display(), reason)
            }
            SsgError::Markdown { path, reason } => {
                write!(f, "{}: markdown error: {}", path.display(), reason)
            }
        }
    }
}

impl Error for SsgError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            SsgError::Io { source, .. } => Some(source),
            SsgError::Yaml { source, .. } => Some(source),
            SsgError::Frontmatter { .. } | SsgError::Markdown { .. } => None,
        }
    }
}
