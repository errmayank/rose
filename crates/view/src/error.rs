use std::{error, fmt};
use taffy::TaffyError;

#[derive(Debug)]
pub enum Error {
    Layout(TaffyError),
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Layout(error) => write!(formatter, "Layout failed: {error}"),
        }
    }
}

impl error::Error for Error {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match self {
            Self::Layout(error) => Some(error),
        }
    }
}
