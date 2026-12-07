mod private {
    pub trait Sealed {}
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Element {
    kind: ElementKind,
    content: Vec<Element>,
}

pub trait IntoContent: private::Sealed {
    fn into_content(self) -> Vec<Element>;
}

impl IntoContent for Element {
    fn into_content(self) -> Vec<Element> {
        vec![self]
    }
}

impl private::Sealed for Element {}

impl IntoContent for Vec<Element> {
    fn into_content(self) -> Vec<Element> {
        self
    }
}

impl private::Sealed for Vec<Element> {}

impl<const CONTENT_COUNT: usize> IntoContent for [Element; CONTENT_COUNT] {
    fn into_content(self) -> Vec<Element> {
        Vec::from(self)
    }
}

impl<const CONTENT_COUNT: usize> private::Sealed for [Element; CONTENT_COUNT] {}

impl Element {
    #[must_use]
    pub fn new() -> Self {
        Self {
            kind: ElementKind::Container,
            content: Vec::new(),
        }
    }

    #[must_use]
    pub(crate) fn text(content: impl Into<String>) -> Self {
        Self {
            kind: ElementKind::Text {
                value: content.into(),
            },
            content: Vec::new(),
        }
    }

    #[must_use]
    pub fn content(mut self, content: impl IntoContent) -> Self {
        self.content = content.into_content();
        self
    }

    #[must_use]
    pub const fn kind(&self) -> &ElementKind {
        &self.kind
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub enum ElementKind {
    #[default]
    Container,
    Text {
        value: String,
    },
}
