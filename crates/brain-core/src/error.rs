use serde::{Serialize, Serializer, ser::SerializeStruct};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    InvalidName(String),
    #[error("{0} is outside the project_brain folder or goes through a symbolic link")]
    OutsideBrain(String),
    #[error("{0} does not exist")]
    NotFound(String),
    #[error("{0} already exists")]
    AlreadyExists(String),
    /// The file on disk is not the one the caller started editing.
    #[error("{0} changed on disk since it was opened")]
    Conflict(String),
    #[error("{0}")]
    Invalid(String),
    #[error("{path}: {source}")]
    Io {
        path: String,
        source: std::io::Error,
    },
}

impl Error {
    pub fn kind(&self) -> &'static str {
        match self {
            Error::InvalidName(_) => "invalidName",
            Error::OutsideBrain(_) => "outsideBrain",
            Error::NotFound(_) => "notFound",
            Error::AlreadyExists(_) => "alreadyExists",
            Error::Conflict(_) => "conflict",
            Error::Invalid(_) => "invalid",
            Error::Io { .. } => "io",
        }
    }
}

impl Serialize for Error {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        let mut s = serializer.serialize_struct("Error", 2)?;
        s.serialize_field("kind", self.kind())?;
        s.serialize_field("message", &self.to_string())?;
        s.end()
    }
}
