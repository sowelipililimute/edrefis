use std::time::Duration;

use bevy::prelude::*;
use lightyear::prelude::{input::native::InputPlugin, *};

use crate::{
    field::{Field, FieldSlot, FieldSlotOf, FieldState, Level, NextPiece, SlotState},
    input::{FrameInputs, InputState},
    profile::{Join, Profile, ProfileChannel, SlotPlayer},
    randomizer::Randomizer,
    room::{
        ClaimSlot, CreateRoom, EndGame, JoinRoom, LeaveRoom, PlayerOf, ReleaseSlot, Room,
        RoomChannel, StartGame, WatcherOf,
    },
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
        app.component::<SlotState>().replicate().predict();
        app.component::<NextPiece>().replicate().predict();
        app.component::<Level>().replicate().predict();
        app.component::<FieldState>().replicate().predict();
        app.component::<Randomizer>().replicate().predict();
        app.component::<InputState>().replicate().predict();
        app.component::<FieldSlot>().replicate().predict();
        app.component::<Profile>().replicate();
        app.component::<SlotPlayer>().replicate();
        app.component::<Field>().replicate();
        app.component::<Room>().replicate();
        app.component::<PlayerOf>().replicate();
        app.component::<WatcherOf>().replicate();

        app.add_channel::<ProfileChannel>(ChannelSettings {
            mode: ChannelMode::OrderedReliable(ReliableSettings::default()),
            ..default()
        })
        .add_direction(NetworkDirection::ClientToServer);
        app.register_message::<Join>()
            .add_direction(NetworkDirection::ClientToServer);

        app.add_channel::<RoomChannel>(ChannelSettings {
            mode: ChannelMode::OrderedReliable(ReliableSettings::default()),
            ..default()
        })
        .add_direction(NetworkDirection::ClientToServer);

        app.register_message::<CreateRoom>()
            .add_direction(NetworkDirection::ClientToServer);
        app.register_message::<JoinRoom>()
            .add_direction(NetworkDirection::ClientToServer)
            .add_map_entities();
        app.register_message::<LeaveRoom>()
            .add_direction(NetworkDirection::ClientToServer);
        app.register_message::<ClaimSlot>()
            .add_direction(NetworkDirection::ClientToServer)
            .add_map_entities();
        app.register_message::<ReleaseSlot>()
            .add_direction(NetworkDirection::ClientToServer)
            .add_map_entities();
        app.register_message::<StartGame>()
            .add_direction(NetworkDirection::ClientToServer)
            .add_map_entities();
        app.register_message::<EndGame>()
            .add_direction(NetworkDirection::ClientToServer)
            .add_map_entities();
    }
}
