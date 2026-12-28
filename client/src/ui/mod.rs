#![allow(dead_code)]

use bevy::{picking::hover::Hovered, prelude::*};

pub mod background;
pub mod border;
pub mod colors;
mod effect;
pub mod events;
pub mod font;
mod plugin;
mod transients;
pub mod widgets;

pub use plugin::plugin;

use crate::ui::transients::{Stateful, Styled};

/// Runs a function on an entity's Node when inserted as a bundle
#[must_use]
pub fn style(f: impl FnOnce(&mut Node) + Send + Sync + 'static) -> impl Bundle {
    effect::effect(move |entity| {
        let mut node = entity.entry::<Node>().or_default().into_mut();
        f(&mut node);
    })
}

/// Runs a function on an entity's ImageNode when inserted as a bundle
#[must_use]
pub fn image_node(f: impl FnOnce(&mut ImageNode) + Send + Sync + 'static) -> impl Bundle {
    effect::effect(move |entity| {
        let mut node = entity.entry::<ImageNode>().or_default().into_mut();
        f(&mut node);
    })
}

pub fn column() -> impl Bundle {
    style(|node| {
        node.display = Display::Flex;
        node.flex_direction = FlexDirection::Column;
    })
}

pub fn row() -> impl Bundle {
    style(|node| {
        node.display = Display::Flex;
        node.flex_direction = FlexDirection::Row;
    })
}

pub fn content_center() -> impl Bundle {
    style(|node| {
        node.align_content = AlignContent::Center;
    })
}

pub fn justify_stretch() -> impl Bundle {
    style(|node| {
        node.justify_content = JustifyContent::Stretch;
    })
}

pub fn grow() -> impl Bundle {
    style(|node| {
        node.flex_grow = 1.;
    })
}

pub fn grid_columns(
    items: impl Into<Vec<RepeatedGridTrack>> + Send + Sync + 'static,
) -> impl Bundle {
    style(|node| {
        node.display = Display::Grid;
        node.grid_template_columns = items.into();
    })
}

pub fn padding(px: f32) -> impl Bundle {
    style(move |node| {
        node.padding = UiRect::all(Val::Px(px));
    })
}

pub fn padding_xy(px_x: f32, px_y: f32) -> impl Bundle {
    style(move |node| {
        node.padding = UiRect::axes(Val::Px(px_x), Val::Px(px_y));
    })
}

pub fn padding_each(top: f32, right: f32, bottom: f32, left: f32) -> impl Bundle {
    style(move |node| {
        node.padding = UiRect::new(Val::Px(left), Val::Px(right), Val::Px(top), Val::Px(bottom))
    })
}

pub fn spacing(px: f32) -> impl Bundle {
    style(move |node| {
        node.row_gap = Val::Px(px);
        node.column_gap = Val::Px(px);
    })
}

pub fn spacing_xy(x: f32, y: f32) -> impl Bundle {
    style(move |node| {
        node.row_gap = Val::Px(y);
        node.column_gap = Val::Px(x);
    })
}

pub fn modular(normal: f32, ratio: f32, rescale: i32) -> f32 {
    if rescale == 0 {
        normal
    } else if rescale < 0 {
        normal * ratio.powi(rescale)
    } else {
        normal * ratio.powi(rescale - 1)
    }
}

pub fn on_hover(bundle: impl transients::TransientBundle<transients::Hover>) -> impl Bundle {
    (bundle.into_transient(), Hovered::default())
}

pub fn on_press(bundle: impl transients::TransientBundle<transients::Press>) -> impl Bundle {
    bundle.into_transient()
}

#[derive(Component, Copy, Clone, Default, Eq, PartialEq, Debug)]
#[component(immutable)]
pub struct Focused(pub bool);

pub fn on_focus(bundle: impl transients::TransientBundle<transients::Focus>) -> impl Bundle {
    (bundle.into_transient(), Focused::default())
}

pub fn text(text: impl Into<String>) -> impl Bundle {
    Text::new(text)
}

pub fn outline(width: i32, offset: i32, color: impl Into<Color>) -> impl Bundle + Stateful {
    Styled::new(Outline {
        width: px(width),
        offset: px(offset),
        color: color.into(),
    })
}

pub fn outline_none() -> impl Bundle + Stateful {
    Styled::new(Outline {
        width: Val::ZERO,
        offset: Val::ZERO,
        color: Color::NONE,
    })
}

pub fn image(image: Handle<Image>) -> impl Bundle {
    image_node(|node| {
        node.image = image;
    })
}

pub fn image_color(color: impl Into<Color>) -> impl Bundle {
    let color = color.into();
    image_node(move |node| {
        node.color = color;
    })
}

pub fn width(length: Val) -> impl Bundle {
    style(move |node| node.width = length)
}

pub fn height(length: Val) -> impl Bundle {
    style(move |node| node.height = length)
}

macro_rules! map_children {
    ($wrap:expr; $($child:expr),* $(,)?) => {
        ::bevy::prelude::children![$($wrap($child)),*]
    };
}
pub(crate) use map_children;
