use std::iter::{self, Once};

use super::transients::{Stateful, Styled};
use bevy::prelude::*;
use smol_str::SmolStr;

/// Runs a function on an entity's TextFont when inserted as a bundle
#[must_use]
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

pub enum FontSpec {
    Handle(Handle<Font>),
    Family(SmolStr),
    Generic(GenericFontFamily),
}

pub fn family(families: impl IntoIterator<Item = FontSpec>) -> impl Bundle {
    let vec: Vec<FontSource> = families
        .into_iter()
        .map(|it| match it {
            FontSpec::Family(it) => FontSource::Family(it),
            FontSpec::Handle(it) => FontSource::Handle(it),
            FontSpec::Generic(it) => FontSource::Generic(it),
        })
        .collect();
    font(move |font| font.font = FontSource::List(vec))
}

impl IntoIterator for FontSpec {
    type Item = FontSpec;
    type IntoIter = Once<FontSpec>;

    fn into_iter(self) -> Self::IntoIter {
        iter::once(self)
    }
}

pub fn typeface(into: impl Into<SmolStr>) -> FontSpec {
    FontSpec::Family(into.into())
}

pub fn handle(handle: Handle<Font>) -> FontSpec {
    FontSpec::Handle(handle)
}

pub fn serif() -> FontSpec {
    FontSpec::Generic(GenericFontFamily::Serif)
}

pub fn sans_serif() -> FontSpec {
    FontSpec::Generic(GenericFontFamily::SansSerif)
}

pub fn cursive() -> FontSpec {
    FontSpec::Generic(GenericFontFamily::Cursive)
}

pub fn fantasy() -> FontSpec {
    FontSpec::Generic(GenericFontFamily::Fantasy)
}

pub fn monospace() -> FontSpec {
    FontSpec::Generic(GenericFontFamily::Monospace)
}

pub fn system_ui() -> FontSpec {
    FontSpec::Generic(GenericFontFamily::SystemUi)
}

pub fn ui_serif() -> FontSpec {
    FontSpec::Generic(GenericFontFamily::UiSerif)
}

pub fn ui_sans_serif() -> FontSpec {
    FontSpec::Generic(GenericFontFamily::UiSansSerif)
}

pub fn ui_monospace() -> FontSpec {
    FontSpec::Generic(GenericFontFamily::UiMonospace)
}

pub fn ui_rounded() -> FontSpec {
    FontSpec::Generic(GenericFontFamily::UiRounded)
}

pub fn emoji() -> FontSpec {
    FontSpec::Generic(GenericFontFamily::Emoji)
}

pub fn math() -> FontSpec {
    FontSpec::Generic(GenericFontFamily::Math)
}

pub fn fang_song() -> FontSpec {
    FontSpec::Generic(GenericFontFamily::FangSong)
}
