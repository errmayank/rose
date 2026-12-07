/// Logical pixels, independent of the display's scale factor.
#[derive(Debug, Default, Clone, Copy, PartialEq, PartialOrd)]
pub struct Pixels(pub f32);

impl Pixels {
    #[must_use]
    pub fn scale(self, factor: f32) -> ScaledPixels {
        ScaledPixels(self.0 * factor)
    }
}

/// Physical pixels, after applying the display's scale factor.
#[derive(Debug, Default, Clone, Copy, PartialEq, PartialOrd)]
pub struct ScaledPixels(pub f32);

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Point<T> {
    pub x: T,
    pub y: T,
}

impl Point<Pixels> {
    #[must_use]
    pub fn scale(self, factor: f32) -> Point<ScaledPixels> {
        Point {
            x: self.x.scale(factor),
            y: self.y.scale(factor),
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Size<T> {
    pub width: T,
    pub height: T,
}

impl Size<Pixels> {
    #[must_use]
    pub fn scale(self, factor: f32) -> Size<ScaledPixels> {
        Size {
            width: self.width.scale(factor),
            height: self.height.scale(factor),
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Bounds<T> {
    pub origin: Point<T>,
    pub size: Size<T>,
}

impl Bounds<Pixels> {
    #[must_use]
    pub fn scale(self, factor: f32) -> Bounds<ScaledPixels> {
        Bounds {
            origin: self.origin.scale(factor),
            size: self.size.scale(factor),
        }
    }
}
