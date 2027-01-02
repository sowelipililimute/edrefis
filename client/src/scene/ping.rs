use std::time::Duration;

use crate::scene::ui::{label, screen_background};
use crate::ui::*;
use bevy::prelude::*;
use bevy::time::common_conditions::on_real_timer;
use lightyear::prelude::*;

use crate::state::SessionState;

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(SessionState::Online), spawn_ping_ui)
        .add_systems(
            Update,
            update_ping_ui
                .run_if(in_state(SessionState::Online))
                .run_if(on_real_timer(Duration::from_secs(2))),
        );
}

#[derive(Component)]
struct PingUi;

fn spawn_ping_ui(mut commands: Commands) {
    commands.spawn((
        DespawnOnExit(SessionState::Online),
        Node {
            position_type: PositionType::Absolute,
            bottom: px(8.),
            right: px(8.),
            ..default()
        },
        column(),
        screen_background(),
        PingUi,
        label(""),
    ));
}

fn update_ping_ui(
    ping: Single<&PingManager>,
    mut ui: Single<&mut Text, With<PingUi>>,
    prediction_window_wait: Res<PredictionWindowWait>,
) {
    let rtt = ping.rtt();
    let jitter = ping.jitter();

    ui.0 = format!(
        "ping: {}ms\njitter: {}ms{}",
        rtt.subsec_millis(),
        jitter.subsec_millis(),
        if prediction_window_wait.is_waiting() {
            "\nlag spike: pausing game until connection reestablished"
        } else {
            ""
        }
    );
}
