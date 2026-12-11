use std::{error, fmt};
use winit::error::{EventLoopError, OsError};

#[derive(Debug)]
pub enum Error {
    InvalidWindowSize { width: u32, height: u32 },
    EventLoop(EventLoopError),
    CreateWindow(OsError),
    CreateRenderer(renderer::Error),
    RenderFrame(renderer::Error),
    DrawView(view::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidWindowSize { width, height } => {
                write!(formatter, "Invalid window size: {width}x{height}")
            }
            Self::EventLoop(error) => write!(formatter, "Event loop failed: {error}"),
            Self::CreateWindow(error) => write!(formatter, "Failed to create window: {error}"),
            Self::CreateRenderer(error) => {
                write!(formatter, "Failed to create renderer: {error}")
            }
            Self::RenderFrame(error) => write!(formatter, "Failed to render frame: {error}"),
            Self::DrawView(error) => write!(formatter, "Failed to draw view: {error}"),
        }
    }
}

impl error::Error for Error {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match self {
            Self::EventLoop(error) => Some(error),
            Self::CreateWindow(error) => Some(error),
            Self::CreateRenderer(error) | Self::RenderFrame(error) => Some(error),
            Self::DrawView(error) => Some(error),
            Self::InvalidWindowSize { .. } => None,
        }
    }
}
