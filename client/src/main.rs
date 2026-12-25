mod graphics;
mod input;
mod scene;
mod state;
mod ui;

use bevy::prelude::*;
use lightyear::prelude::*;
use logic::{
    field::field_system,
    protocol::{ProtocolPlugin, tick_duration},
};

use crate::{
    input::GameInputPlugin,
    state::{ClientState, NetworkState},
};

fn main() {
    let app_window = Some(Window {
        title: "edrefis".into(),
        ..default()
    });

    let mut app: App = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: app_window,
        ..default()
    }))
    .add_plugins((
        client::ClientPlugins {
            tick_duration: tick_duration(),
        },
        ProtocolPlugin,
    ))
    .add_plugins(GameInputPlugin)
    .init_state::<ClientState>()
    .init_resource::<PredictionManager>()
    .add_sub_state::<NetworkState>()
    .add_plugins(scene::title::plugin)
    .add_plugins(scene::game::plugin)
    .add_plugins(ui::plugin)
    .add_plugins(graphics::assets::plugin)
    .add_plugins(graphics::background::plugin)
    .add_plugins(graphics::wells::plugin)
    .add_plugins(graphics::scaling::plugin)
    .add_systems(FixedUpdate, field_system);

    app.run();
}
