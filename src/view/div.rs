use crate::{
    Error,
    scene::{Bounds, Color, Edges, Pixels},
    view::{
        Element, ElementContext,
        element::AnyElement,
        layout::{FlexDirection, LayoutId, Length, Style},
    },
};

#[derive(Debug, Default)]
pub struct Div {
    style: Style,
    background: Option<Color>,
    children: Vec<AnyElement>,
}

impl Div {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn width(mut self, width: Pixels) -> Self {
        self.style.size.width = Length::Pixels(width);
        self
    }

    #[must_use]
    pub fn height(mut self, height: Pixels) -> Self {
        self.style.size.height = Length::Pixels(height);
        self
    }

    #[must_use]
    pub fn flex_direction(mut self, flex_direction: FlexDirection) -> Self {
        self.style.flex_direction = flex_direction;
        self
    }

    #[must_use]
    pub fn padding(mut self, padding: Pixels) -> Self {
        self.style.padding = Edges::all(padding);
        self
    }

    #[must_use]
    pub fn gap(mut self, gap: Pixels) -> Self {
        self.style.gap = gap;
        self
    }

    #[must_use]
    pub fn background(mut self, background: Color) -> Self {
        self.background = Some(background);
        self
    }

    #[must_use]
    pub fn child(mut self, child: impl Element) -> Self {
        self.children.push(AnyElement::new(child));
        self
    }

    #[must_use]
    pub fn children(mut self, children: impl IntoIterator<Item = impl Element>) -> Self {
        self.children
            .extend(children.into_iter().map(AnyElement::new));
        self
    }
}

impl Element for Div {
    type RequestLayoutState = ();

    fn request_layout(&mut self, context: &mut ElementContext) -> Result<(LayoutId, ()), Error> {
        let children = self
            .children
            .iter_mut()
            .map(|child| child.request_layout(context))
            .collect::<Result<Vec<_>, _>>()?;
        let layout_id = context.request_layout(self.style, &children)?;

        Ok((layout_id, ()))
    }

    fn paint(
        &mut self,
        bounds: Bounds<Pixels>,
        (): &mut (),
        context: &mut ElementContext,
    ) -> Result<(), Error> {
        if let Some(background) = self.background {
            context.paint_quad(bounds, background);
        }

        for child in &mut self.children {
            child.paint(context)?;
        }

        Ok(())
    }
}
