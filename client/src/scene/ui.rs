use crate::ui::*;
use bevy::{
    prelude::*,
    text::{EditableText, TextCursorStyle},
    ui::auto_directional_navigation::AutoDirectionalNavigation,
    ui_widgets::{Button, TextInput},
};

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
    )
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
        padding_xy(spacing_scale(2), spacing_scale(1)),
        border::rounded(4.),
        border::color(colors::SLATE_500),
        border::width(1),
        background::color(colors::SLATE_200),
        border::shadow(colors::BLACK.with_alpha(0.05), (0., 1.), 0., 2.),
        font::color(colors::SLATE_900),
        font::size(text_scale(1)),
        on_hover(background::color(colors::SLATE_300)),
        on_press((background::color(colors::SLATE_400), border::shadow_none())),
        outline_none(),
        on_focus(outline(2, 0, colors::BLUE_300)),
        AutoDirectionalNavigation::default(),
        font::family(font::typeface("Hanken Grotesk")),
    )
}
