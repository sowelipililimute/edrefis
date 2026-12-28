use super::{
    style,
    transients::{Stateful, Styled},
};
use bevy::prelude::*;

pub fn color(color: impl Into<Color>) -> impl Bundle + Stateful {
    Styled::new(BorderColor::all(color))
}

pub fn width(size: i32) -> impl Bundle {
    style(move |node| {
        node.border = UiRect::all(Val::Px(size as f32));
    })
}

pub fn width_xy(horizontal: f32, vertical: f32) -> impl Bundle {
    style(move |node| {
        node.border = UiRect::axes(Val::Px(horizontal as f32), Val::Px(vertical as f32));
    })
}

pub fn width_each(top: f32, right: f32, bottom: f32, left: f32) -> impl Bundle {
    style(move |node| {
        node.border = UiRect::new(Val::Px(left), Val::Px(right), Val::Px(top), Val::Px(bottom))
    })
}

pub fn rounded(by: f32) -> impl Bundle {
    style(move |node| {
        node.border_radius = BorderRadius::all(CornerRadius::all(Val::Px(by)));
    })
}

pub fn shadow(
    color: impl Into<Color>,
    offset: (f32, f32),
    size: f32,
    blur: f32,
) -> impl Bundle + Stateful {
    Styled::new(BoxShadow::new(
        color.into(),
        Val::Px(offset.0),
        Val::Px(offset.1),
        Val::Px(size),
        Val::Px(blur),
    ))
}

pub fn shadow_none() -> impl Bundle + Stateful {
    Styled::new(BoxShadow(Vec::new()))
}
