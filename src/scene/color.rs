#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color {
    pub red: f32,
    pub green: f32,
    pub blue: f32,
    pub alpha: f32,
}

impl Default for Color {
    fn default() -> Self {
        Self {
            red: 24.0 / 255.0,
            green: 24.0 / 255.0,
            blue: 24.0 / 255.0,
            alpha: 1.0,
        }
    }
}
