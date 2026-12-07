use crate::Element;

#[derive(Debug, Default, Clone, Copy)]
pub struct Text;

impl Text {
    #[expect(
        clippy::new_ret_no_self,
        reason = "Text becomes its own element once elements move to a trait"
    )]
    #[must_use]
    pub fn new(content: impl Into<String>) -> Element {
        Element::text(content)
    }
}
