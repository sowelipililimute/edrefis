pub mod graphics;
pub mod input;

use bevy::prelude::*;
use graphics::GameViewPlugin;
use input::GameInputPlugin;
use logic::field::{field_system, spawn_field};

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
    .add_plugins((GameViewPlugin, GameInputPlugin))
    .insert_resource(Time::<Fixed>::from_hz(60.0))
    .add_systems(Startup, spawn_field)
    .add_systems(FixedUpdate, field_system);

    app.run();
}
