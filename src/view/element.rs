use std::fmt;

use crate::{
    Error,
    scene::{Bounds, Color, Pixels, Point, Quad, Scene},
    view::layout::{LayoutEngine, LayoutId, Style},
};

pub trait Element: 'static {
    type RequestLayoutState: 'static;

    /// # Errors
    ///
    /// Returns an error when the layout engine rejects the element's layout request.
    fn request_layout(
        &mut self,
        context: &mut ElementContext,
    ) -> Result<(LayoutId, Self::RequestLayoutState), Error>;

    /// # Errors
    ///
    /// Returns an error when the layout of the element or its children cannot be read.
    fn paint(
        &mut self,
        bounds: Bounds<Pixels>,
        request_layout: &mut Self::RequestLayoutState,
        context: &mut ElementContext,
    ) -> Result<(), Error>;
}

#[derive(Debug)]
pub struct ElementContext {
    pub(crate) layout: LayoutEngine,
    pub(crate) scene: Scene,
    scale_factor: f32,
    parent_origin: Point<Pixels>,
}

impl ElementContext {
    pub(crate) fn new(scale_factor: f32) -> Self {
        Self {
            layout: LayoutEngine::default(),
            scene: Scene::new(),
            scale_factor,
            parent_origin: Point::default(),
        }
    }

    /// # Errors
    ///
    /// Returns an error when the layout engine rejects the style or children.
    pub fn request_layout(
        &mut self,
        style: Style,
        children: &[LayoutId],
    ) -> Result<LayoutId, Error> {
        self.layout.request_layout(style, children)
    }

    pub fn paint_quad(&mut self, bounds: Bounds<Pixels>, background: Color) {
        self.scene.insert_quad(Quad {
            bounds: bounds.scale(self.scale_factor),
            background,
        });
    }
}

pub(crate) struct AnyElement(Box<dyn ElementObject>);

impl fmt::Debug for AnyElement {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("AnyElement").finish_non_exhaustive()
    }
}

impl AnyElement {
    pub(crate) fn new(element: impl Element) -> Self {
        Self(Box::new(ElementState {
            element,
            layout: None,
        }))
    }

    pub(crate) fn request_layout(
        &mut self,
        context: &mut ElementContext,
    ) -> Result<LayoutId, Error> {
        self.0.request_layout(context)
    }

    pub(crate) fn paint(&mut self, context: &mut ElementContext) -> Result<(), Error> {
        self.0.paint(context)
    }
}

trait ElementObject {
    fn request_layout(&mut self, context: &mut ElementContext) -> Result<LayoutId, Error>;

    fn paint(&mut self, context: &mut ElementContext) -> Result<(), Error>;
}

struct ElementState<E: Element> {
    element: E,
    layout: Option<(LayoutId, E::RequestLayoutState)>,
}

impl<E: Element> ElementObject for ElementState<E> {
    fn request_layout(&mut self, context: &mut ElementContext) -> Result<LayoutId, Error> {
        let (layout_id, request_layout) = self.element.request_layout(context)?;
        self.layout = Some((layout_id, request_layout));

        Ok(layout_id)
    }

    fn paint(&mut self, context: &mut ElementContext) -> Result<(), Error> {
        let Some((layout_id, request_layout)) = self.layout.as_mut() else {
            return Ok(());
        };
        let relative_bounds = context.layout.relative_bounds(*layout_id)?;
        let bounds = Bounds {
            origin: context.parent_origin + relative_bounds.origin,
            size: relative_bounds.size,
        };
        let parent_origin = std::mem::replace(&mut context.parent_origin, bounds.origin);
        let result = self.element.paint(bounds, request_layout, context);
        context.parent_origin = parent_origin;

        result
    }
}
