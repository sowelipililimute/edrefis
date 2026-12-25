use crate::{scene::ui::button, state::NetworkState, ui::*};
use bevy::prelude::*;

use crate::state::ClientState;

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(ClientState::Title), setup)
        .add_observer(update);
}

#[derive(Event, Clone, Debug)]
enum Action {
    Singleplayer,
    Multiplayer,
    Settings,
    Exit,
}

fn update(
    event: On<Action>,
    mut next_state: ResMut<NextState<ClientState>>,
    mut next_network_state: ResMut<NextState<NetworkState>>,
    mut exit: MessageWriter<AppExit>,
) {
    match event.event() {
        Action::Singleplayer => {
            next_state.set(ClientState::InGame);
            next_network_state.set(NetworkState::Singleplayer);
        }
        Action::Multiplayer => {
            next_state.set(ClientState::InGame);
            next_network_state.set(NetworkState::Multiplayer);
        }
        Action::Settings => {
            next_state.set(ClientState::Options);
        }
        Action::Exit => {
            exit.write(AppExit::Success);
        }
    }
}

fn setup(mut commands: Commands) {
    commands.spawn((
        DespawnOnExit(ClientState::Title),
        column(),
        spacing(4.),
        padding(10.),
        style(|node| {
            node.width = Val::Vw(100.);
            node.height = Val::Vh(100.);
        }),
        background::color(colors::WHITE),
        children![
            (text("edrefis"), font::color(colors::BLACK),),
            (
                button(),
                text("start singleplayer game"),
                events::on_activate(Action::Singleplayer)
            ),
            (
                button(),
                text("start multiplayer game"),
                events::on_activate(Action::Multiplayer)
            ),
            (
                button(),
                text("settings"),
                events::on_activate(Action::Settings)
            ),
            (button(), text("exit"), events::on_activate(Action::Exit)),
        ],
    ));
}
