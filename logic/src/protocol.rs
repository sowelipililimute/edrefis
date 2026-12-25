use std::time::Duration;

use bevy::prelude::*;
use lightyear::prelude::{input::native::InputPlugin, *};

use crate::{
    field::{GameState, Level},
    input::{FrameInputs, InputState},
    piece::Piece,
    randomizer::Randomizer,
    well::Well,
};

pub const PROTOCOL_ID: u64 = 0;
pub const DEFAULT_ADDRESS: &str = "127.0.0.1:8088";
pub const MAX_PLAYERS: usize = 8;

pub const DEV_PRIVATE_KEY: [u8; 32] = [0; 32];
pub const DEV_CERT_DIGEST_PATH: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/../target/cert-digest.txt");

pub fn tick_duration() -> Duration {
    Duration::from_secs_f64(1.0 / 60.0)
}

pub struct ProtocolPlugin;

impl Plugin for ProtocolPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(InputPlugin::<FrameInputs>::default());

        app.component::<Well>().replicate().predict();
        app.component::<Piece>().replicate().predict();
        app.component::<Level>().replicate().predict();
        app.component::<GameState>().replicate().predict();
        app.component::<Randomizer>().replicate().predict();
        app.component::<InputState>().replicate().predict();
    }
}
