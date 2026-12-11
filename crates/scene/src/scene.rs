mod color;
mod geometry;

pub use self::{
    color::Color,
    geometry::{Bounds, Edges, Pixels, Point, ScaledPixels, Size},
};

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Scene {
    quads: Vec<Quad>,
}

impl Scene {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert_quad(&mut self, quad: Quad) {
        self.quads.push(quad);
    }

    #[must_use]
    pub fn quads(&self) -> &[Quad] {
        &self.quads
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Quad {
    pub bounds: Bounds<ScaledPixels>,
    pub background: Color,
}
