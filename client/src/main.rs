pub mod graphics;
pub mod input;
pub mod net;

use bevy::prelude::*;
use graphics::GameViewPlugin;
use input::GameInputPlugin;
use net::NetPlugin;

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
    .add_plugins((NetPlugin, GameViewPlugin, GameInputPlugin));

    app.run();
}
