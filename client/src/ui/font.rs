use super::transients::{Stateful, Styled};
use bevy::prelude::*;

/// Runs a function on an entity's TextFont when inserted as a bundle
fn font(f: impl FnOnce(&mut TextFont) + Send + Sync + 'static) -> impl Bundle {
    super::effect::effect(move |entity| {
        let mut node = entity.entry::<TextFont>().or_default().into_mut();
        f(&mut node);
    })
}

pub fn color(color: impl Into<Color>) -> impl Bundle + Stateful {
    Styled::new(TextColor(color.into()))
}

pub fn size(size: f32) -> impl Bundle {
    font(move |font| font.font_size = FontSize::Px(size))
}

pub fn hairline() -> impl Bundle {
    font(move |font| font.weight = FontWeight::THIN)
}

pub fn extra_light() -> impl Bundle {
    font(move |font| font.weight = FontWeight::EXTRA_LIGHT)
}

pub fn light() -> impl Bundle {
    font(move |font| font.weight = FontWeight::LIGHT)
}

pub fn regular() -> impl Bundle {
    font(move |font| font.weight = FontWeight::NORMAL)
}

pub fn medium() -> impl Bundle {
    font(move |font| font.weight = FontWeight::MEDIUM)
}

pub fn semi_bold() -> impl Bundle {
    font(move |font| font.weight = FontWeight::SEMIBOLD)
}

pub fn bold() -> impl Bundle {
    font(move |font| font.weight = FontWeight::BOLD)
}

pub fn extra_bold() -> impl Bundle {
    font(move |font| font.weight = FontWeight::EXTRA_BOLD)
}

pub fn heavy() -> impl Bundle {
    font(move |font| font.weight = FontWeight::BLACK)
}
