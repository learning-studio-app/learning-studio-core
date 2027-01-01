use std::fmt;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// The caller asked for something the rules refuse. The text may be shown to the teacher.
    Refused(String),
    /// A file could not be read or written.
    Files(String),
    /// The place synced with could not be reached or would not take the change. Nothing was
    /// lost: a later sync goes on from here.
    Remote(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Refused(why) | Error::Files(why) | Error::Remote(why) => f.write_str(why),
        }
    }
}

impl std::error::Error for Error {}

pub fn refused<T>(why: impl Into<String>) -> Result<T> {
    Err(Error::Refused(why.into()))
}
