//! The crate's error type.

/// The crate-wide result type.
pub type Result<T> = std::result::Result<T, Error>;

/// The error type used throughout this crate.
#[derive(Debug)]
pub enum Error {
    /// An I/O operation failed (terminal device, file, or child process).
    Io(std::io::Error),

    /// A failure that does not fit any other variant.
    Message(String),
}

impl Error {
    /// Makes a [`Error::Message`] from anything printable.
    pub fn message<T: std::fmt::Display>(message: T) -> Self {
        Self::Message(message.to_string())
    }
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(f, "{error}"),
            Self::Message(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Message(_) => None,
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<std::process::ExitStatus> for Error {
    fn from(status: std::process::ExitStatus) -> Self {
        Self::Message(format!("process exited with {status}"))
    }
}
