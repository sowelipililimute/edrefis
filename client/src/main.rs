mod graphics;
mod input;
mod net;
mod scene;
mod state;
mod ui;

use bevy::{
    input_focus::directional_navigation::DirectionalNavigationPlugin, prelude::*,
    settings::SettingsPlugin,
};
use lightyear::prelude::*;
use logic::{
    field::field_system,
    protocol::{ProtocolPlugin, tick_duration},
};

use crate::{
    input::{GameInputPlugin, KeyBindings},
    net::{MAX_LAG_TICKS, update_lag_wait},
    scene::{game::ProfileSettings, loader::LoadingAssets},
    state::{ClientState, SessionState},
    ui::colors,
};

fn main() {
    let app_window = Some(Window {
        title: "edrefis".into(),
        ..default()
    });

    let mut app: App = App::new();
    app.insert_resource(Time::<Fixed>::from_duration(tick_duration()));
    app.add_plugins(
        DefaultPlugins
            .build()
            .disable::<bevy::ui_widgets::ButtonPlugin>()
            .set(WindowPlugin {
                primary_window: app_window,
                ..default()
            })
            .set(AssetPlugin {
                meta_check: bevy::asset::AssetMetaCheck::Never,
                ..default()
            }),
    )
    .add_plugins((
        client::ClientPlugins {
            tick_duration: tick_duration(),
        },
        ProtocolPlugin,
    ))
    .register_type::<KeyBindings>()
    .register_type::<ProfileSettings>()
    .add_plugins(SettingsPlugin::new("cc.blackquill.edrefis"))
    .add_plugins(GameInputPlugin)
    .add_plugins(DirectionalNavigationPlugin)
    .init_state::<ClientState>()
    .init_resource::<LoadingAssets>()
    .init_resource::<PredictionManager>()
    .insert_resource(
        InputTimelineConfig::default().with_input_delay(client::InputDelayConfig {
            minimum_input_delay_ticks: 0,
            maximum_input_delay_before_prediction: 0,
            maximum_predicted_ticks: MAX_LAG_TICKS,
        }),
    )
    .add_sub_state::<SessionState>()
    .add_plugins(scene::title::plugin)
    .add_plugins(scene::game::plugin)
    .add_plugins(scene::local_room::plugin)
    .add_plugins(scene::room_browser::plugin)
    .add_plugins(scene::settings::plugin)
    .add_plugins(scene::loader::plugin)
    .add_plugins(scene::directional_navigation::plugin)
    .add_plugins(scene::seat_menu::plugin)
    .add_plugins(scene::seats::plugin)
    .add_plugins(scene::toast::plugin)
    .add_plugins(scene::ping::plugin)
    .add_plugins(ui::plugin)
    .add_plugins(graphics::assets::plugin)
    .add_plugins(graphics::background::plugin)
    .add_plugins(graphics::wells::plugin)
    .add_plugins(graphics::scaling::plugin)
    .add_systems(FixedUpdate, field_system::<With<Predicted>>)
    .insert_resource(ClearColor(colors::BLACK))
    .add_systems(Startup, |mut commands: Commands| {
        commands.spawn(Camera2d);
    })
    .add_systems(
        PostUpdate,
        update_lag_wait
            .after(ReplicationSystems::Receive)
            .after(SyncSystems::Sync),
    );

    app.run();
}
