use std::f32::consts::FRAC_PI_2;

use crate::ui::{row, *};
use bevy::{
    prelude::*,
    text::{EditableText, TextCursorStyle},
    ui::auto_directional_navigation::AutoDirectionalNavigation,
    ui_widgets::{Button, TextInput},
};

pub const ACCENT: Color = Color::srgb_u32(0xF04400);
pub const FOREGROUND: Color = Color::srgb_u32(0xFFF1D6);
pub const TITLE_TEXT: f32 = 72.;
pub const HANKEN_CAP_HEIGHT: f32 = 0.697;
pub const HANKEN_BASELINE: f32 = 0.9485;
pub const LOGO_SIZE: f32 = TITLE_TEXT * HANKEN_CAP_HEIGHT;

pub fn spacing_scale(rescale: i32) -> f32 {
    modular(2., 1.25, rescale)
}

pub fn text_scale(rescale: i32) -> f32 {
    modular(16., 1.25, rescale)
}

pub fn label(content: impl Into<String>) -> impl Bundle {
    (
        text(content),
        font::family(font::typeface("Hanken Grotesk")),
        font::color(FOREGROUND),
    )
}

pub fn title(content: impl Into<String>) -> impl Bundle {
    (label(content), font::bold(), font::size(TITLE_TEXT))
}

pub fn header(content: impl Into<String>) -> impl Bundle {
    (label(content), font::bold(), font::size(text_scale(6)))
}

pub fn text_field() -> impl Bundle {
    (
        TextInput,
        EditableText {
            max_characters: Some(16),
            visible_width: Some(20.),
            allow_newlines: false,
            ..default()
        },
        TextCursorStyle::default(),
        border::rounded(4.),
        border::color(colors::SLATE_500),
        border::width(1),
        background::color(colors::SLATE_100),
        border::shadow(colors::BLACK.with_alpha(0.05), (0., 1.), 0., 2.),
        font::color(colors::SLATE_900),
        font::size(text_scale(1)),
    )
}

pub fn button() -> impl Bundle {
    (
        Button::default(),
        item_padding(),
        font::color(FOREGROUND),
        font::size(text_scale(3)),
        background::color(colors::TRANSPARENT),
        on_hover(background::color(ACCENT.with_alpha(0.5))),
        on_press(background::color(ACCENT.with_alpha(0.7))),
        on_focus(background::color(ACCENT)),
        AutoDirectionalNavigation::default(),
        font::family(font::typeface("Hanken Grotesk")),
    )
}

pub fn item_row(child: impl Bundle) -> impl Bundle {
    (
        row(),
        justify_stretch(),
        padding_xy(0., spacing_scale(4)),
        border::color(FOREGROUND),
        border::width_each(0., 0., 2., 0.),
        children![(child, grow())],
    )
}

pub fn screen_background() -> impl Bundle {
    (
        padding(10.),
        background::color(colors::BLACK.with_alpha(0.85)),
    )
}

pub fn gradient_taper() -> impl Bundle {
    (
        width(px(48.)),
        background::gradient(
            FRAC_PI_2,
            [
                (colors::BLACK.with_alpha(0.85), 0.),
                (colors::BLACK.with_alpha(0.77), 25.),
                (colors::BLACK.with_alpha(0.53), 50.),
                (colors::BLACK.with_alpha(0.19), 75.),
                (colors::TRANSPARENT, 100.),
            ],
        ),
    )
}

pub fn item_padding() -> impl Bundle {
    padding_xy(spacing_scale(4), spacing_scale(3))
}
