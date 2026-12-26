use std::time::Duration;

use bevy::prelude::*;
use lightyear::prelude::{input::native::InputPlugin, *};

use crate::{
    field::{ActivePieceState, FieldSlot, FieldSlotOf, GameState, Level, NextPiece},
    input::{FrameInputs, InputState},
    randomizer::Randomizer,
    well::Well,
};

pub const DEV_CERT_DIGEST_PATH: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/../target/cert-digest.txt");

pub fn tick_duration() -> Duration {
    Duration::from_secs_f64(1.0 / 61.68)
}

pub struct ProtocolPlugin;

impl Plugin for ProtocolPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(InputPlugin::<FrameInputs> {
            config: input::InputConfig {
                rebroadcast_inputs: true,
                ..default()
            },
        });

        app.component::<Well>().replicate().predict();
        app.component::<FieldSlotOf>().replicate();
        app.component::<ActivePieceState>().replicate().predict();
        app.component::<NextPiece>().replicate().predict();
        app.component::<Level>().replicate().predict();
        app.component::<GameState>().replicate().predict();
        app.component::<Randomizer>().replicate().predict();
        app.component::<InputState>().replicate().predict();
        app.component::<FieldSlot>().replicate().predict();
    }
}
