use std::{error, fmt};
use taffy::TaffyError;
use wgpu::{CreateSurfaceError, RequestAdapterError, RequestDeviceError};
use winit::error::{EventLoopError, OsError};

#[derive(Debug)]
pub enum Error {
    InvalidWindowSize { width: u32, height: u32 },
    EventLoop(EventLoopError),
    CreateWindow(OsError),
    CreateSurface(CreateSurfaceError),
    RequestAdapter(RequestAdapterError),
    RequestDevice(RequestDeviceError),
    UnsupportedSurface,
    SurfaceValidation,
    TooManyQuads { count: usize },
    Layout(TaffyError),
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidWindowSize { width, height } => {
                write!(formatter, "Invalid window size: {width}x{height}")
            }
            Self::EventLoop(error) => write!(formatter, "Event loop failed: {error}"),
            Self::CreateWindow(error) => write!(formatter, "Failed to create window: {error}"),
            Self::CreateSurface(error) => write!(formatter, "Failed to create surface: {error}"),
            Self::RequestAdapter(error) => write!(formatter, "Failed to request adapter: {error}"),
            Self::RequestDevice(error) => write!(formatter, "Failed to request device: {error}"),
            Self::UnsupportedSurface => formatter.write_str("No supported surface format found"),
            Self::SurfaceValidation => formatter.write_str("Surface validation failed"),
            Self::TooManyQuads { count } => write!(formatter, "Too many quads to render: {count}"),
            Self::Layout(error) => write!(formatter, "Layout failed: {error}"),
        }
    }
}

impl error::Error for Error {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match self {
            Self::EventLoop(error) => Some(error),
            Self::CreateWindow(error) => Some(error),
            Self::CreateSurface(error) => Some(error),
            Self::RequestAdapter(error) => Some(error),
            Self::RequestDevice(error) => Some(error),
            Self::Layout(error) => Some(error),
            Self::InvalidWindowSize { .. }
            | Self::UnsupportedSurface
            | Self::SurfaceValidation
            | Self::TooManyQuads { .. } => None,
        }
    }
}
