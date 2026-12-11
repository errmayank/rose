use crate::{
    Error,
    scene::{Pixels, Scene, Size},
    view::{Element, ElementContext, element::AnyElement},
};

pub trait Render {
    fn render(&mut self) -> impl Element;
}

/// Renders the view, lays it out to fill the viewport and paints it into a new scene.
///
/// # Errors
///
/// Returns an error when the element tree cannot be laid out.
pub(crate) fn draw(
    view: &mut impl Render,
    viewport_size: Size<Pixels>,
    scale_factor: f32,
) -> Result<Scene, Error> {
    let mut context = ElementContext::new(scale_factor);
    let mut root = AnyElement::new(view.render());
    let root_layout_id = root.request_layout(&mut context)?;

    context
        .layout
        .compute_layout(root_layout_id, viewport_size)?;
    root.paint(&mut context)?;

    Ok(context.scene)
}
