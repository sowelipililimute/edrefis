use crate::ui::{image_node, widgets::cover::ImageCover};

use super::transients::{Stateful, Styled};
use bevy::prelude::*;

pub fn color(color: impl Into<Color>) -> impl Bundle + Stateful {
    Styled::new(BackgroundColor(color.into()))
}

pub fn gradient(
    angle: f32,
    colors: impl IntoIterator<Item = (impl Into<Color>, f32)>,
) -> impl Bundle + Stateful {
    Styled::new(BackgroundGradient(vec![Gradient::Linear(LinearGradient {
        color_space: InterpolationColorSpace::LinearRgba,
        angle,
        stops: colors
            .into_iter()
            .map(|it| ColorStop::new(it.0, Val::Percent(it.1)))
            .collect(),
    })]))
}

pub fn gradient_auto(
    angle: f32,
    colors: impl IntoIterator<Item = impl Into<Color>>,
) -> impl Bundle + Stateful {
    Styled::new(BackgroundGradient(vec![Gradient::Linear(LinearGradient {
        color_space: InterpolationColorSpace::LinearRgba,
        angle,
        stops: colors.into_iter().map(|it| ColorStop::auto(it)).collect(),
    })]))
}

pub fn image(image: Handle<Image>) -> impl Bundle {
    (
        ImageCover,
        image_node(|node| {
            node.image = image;
            node.image_mode = NodeImageMode::Stretch;
            node.visual_box = VisualBox::PaddingBox;
        }),
    )
}
