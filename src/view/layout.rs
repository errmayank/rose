use taffy::{AvailableSpace, Dimension, LengthPercentage, NodeId, Rect, TaffyTree};

use crate::{
    Error,
    scene::{Bounds, Edges, Pixels, Point, Size},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LayoutId(NodeId);

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct Style {
    pub size: Size<Length>,
    pub flex_direction: FlexDirection,
    pub padding: Edges<Pixels>,
    pub gap: Pixels,
}

impl Style {
    fn to_taffy(self) -> taffy::Style {
        taffy::Style {
            flex_direction: match self.flex_direction {
                FlexDirection::Row => taffy::FlexDirection::Row,
                FlexDirection::Column => taffy::FlexDirection::Column,
            },
            size: taffy::Size {
                width: dimension(self.size.width),
                height: dimension(self.size.height),
            },
            padding: Rect {
                left: LengthPercentage::length(self.padding.left.0),
                right: LengthPercentage::length(self.padding.right.0),
                top: LengthPercentage::length(self.padding.top.0),
                bottom: LengthPercentage::length(self.padding.bottom.0),
            },
            gap: taffy::Size {
                width: LengthPercentage::length(self.gap.0),
                height: LengthPercentage::length(self.gap.0),
            },
            ..taffy::Style::default()
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub enum Length {
    #[default]
    Auto,
    Pixels(Pixels),
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum FlexDirection {
    #[default]
    Row,
    Column,
}

#[derive(Debug, Default)]
pub(crate) struct LayoutEngine {
    taffy: TaffyTree,
}

impl LayoutEngine {
    pub(crate) fn request_layout(
        &mut self,
        style: Style,
        children: &[LayoutId],
    ) -> Result<LayoutId, Error> {
        let children: Vec<NodeId> = children.iter().map(|child| child.0).collect();
        let node = self
            .taffy
            .new_with_children(style.to_taffy(), &children)
            .map_err(Error::Layout)?;

        Ok(LayoutId(node))
    }

    /// Lays out the tree under `root`, stretching the root's unsized axes to fill the viewport.
    pub(crate) fn compute_layout(
        &mut self,
        root: LayoutId,
        viewport_size: Size<Pixels>,
    ) -> Result<(), Error> {
        let mut root_style = self.taffy.style(root.0).map_err(Error::Layout)?.clone();

        if root_style.size.width == Dimension::auto() {
            root_style.size.width = Dimension::length(viewport_size.width.0);
        }
        if root_style.size.height == Dimension::auto() {
            root_style.size.height = Dimension::length(viewport_size.height.0);
        }

        self.taffy
            .set_style(root.0, root_style)
            .map_err(Error::Layout)?;
        self.taffy
            .compute_layout(
                root.0,
                taffy::Size {
                    width: AvailableSpace::Definite(viewport_size.width.0),
                    height: AvailableSpace::Definite(viewport_size.height.0),
                },
            )
            .map_err(Error::Layout)
    }

    /// Returns the bounds of `layout_id` relative to its parent's origin.
    pub(crate) fn relative_bounds(&self, layout_id: LayoutId) -> Result<Bounds<Pixels>, Error> {
        let layout = self.taffy.layout(layout_id.0).map_err(Error::Layout)?;

        Ok(Bounds {
            origin: Point {
                x: Pixels(layout.location.x),
                y: Pixels(layout.location.y),
            },
            size: Size {
                width: Pixels(layout.size.width),
                height: Pixels(layout.size.height),
            },
        })
    }
}

fn dimension(length: Length) -> Dimension {
    match length {
        Length::Auto => Dimension::auto(),
        Length::Pixels(pixels) => Dimension::length(pixels.0),
    }
}
