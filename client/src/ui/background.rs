use super::transients::{Stateful, Styled};
use bevy::prelude::*;

pub fn color(color: impl Into<Color>) -> impl Bundle + Stateful {
    Styled::new(BackgroundColor(color.into()))
}
