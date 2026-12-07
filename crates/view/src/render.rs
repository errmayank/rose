use crate::Element;

pub trait Render {
    fn render(&mut self) -> Element;
}
