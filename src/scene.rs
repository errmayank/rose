mod color;
mod geometry;

pub use self::{
    color::Color,
    geometry::{Bounds, Edges, Pixels, Point, Size},
};

pub(crate) use self::geometry::ScaledPixels;

#[derive(Debug, Default, Clone, PartialEq)]
pub(crate) struct Scene {
    quads: Vec<Quad>,
}

impl Scene {
    #[must_use]
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn insert_quad(&mut self, quad: Quad) {
        self.quads.push(quad);
    }

    #[must_use]
    pub(crate) fn quads(&self) -> &[Quad] {
        &self.quads
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub(crate) struct Quad {
    pub(crate) bounds: Bounds<ScaledPixels>,
    pub(crate) background: Color,
}
