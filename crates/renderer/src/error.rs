use std::{error, fmt};
use wgpu::{CreateSurfaceError, RequestAdapterError, RequestDeviceError};

#[derive(Debug)]
pub enum Error {
    CreateSurface(CreateSurfaceError),
    RequestAdapter(RequestAdapterError),
    RequestDevice(RequestDeviceError),
    UnsupportedSurface,
    SurfaceValidation,
    TooManyQuads { count: usize },
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CreateSurface(error) => write!(formatter, "Failed to create surface: {error}"),
            Self::RequestAdapter(error) => write!(formatter, "Failed to request adapter: {error}"),
            Self::RequestDevice(error) => write!(formatter, "Failed to request device: {error}"),
            Self::UnsupportedSurface => formatter.write_str("No supported surface format found"),
            Self::SurfaceValidation => formatter.write_str("Surface validation failed"),
            Self::TooManyQuads { count } => write!(formatter, "Too many quads to render: {count}"),
        }
    }
}

impl error::Error for Error {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match self {
            Self::CreateSurface(error) => Some(error),
            Self::RequestAdapter(error) => Some(error),
            Self::RequestDevice(error) => Some(error),
            Self::UnsupportedSurface | Self::SurfaceValidation | Self::TooManyQuads { .. } => None,
        }
    }
}
