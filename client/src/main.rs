pub mod gpu;
pub mod graphics;
pub mod input;

use bevy::prelude::*;

fn main() {
    let app_window = Some(Window {
        title: "edrefis".into(),
        ..default()
    });

    let mut app: App = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: app_window,
        ..default()
    }));

    app.run();
}
