use crate::{state::NetworkState, ui::*};
use bevy::{prelude::*, ui_widgets::Button};
use logic::field::field_bundle;

use crate::state::ClientState;

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(ClientState::Title), setup)
        .add_observer(update);
}

fn spacing_scale(rescale: i32) -> f32 {
    modular(2., 1.25, rescale)
}

fn text_scale(rescale: i32) -> f32 {
    modular(16., 1.25, rescale)
}

fn button() -> impl Bundle {
    (
        Button::default(),
        padding_xy(spacing_scale(2), spacing_scale(1)),
        border::rounded(4.),
        border::color(colors::SLATE_500),
        border::width(1),
        background::color(colors::SLATE_200),
        border::shadow(colors::BLACK.with_alpha(0.05), (0., 1.), 0., 2.),
        font::color(colors::SLATE_900),
        font::size(text_scale(1)),
        on_hover(background::color(colors::SLATE_300)),
        on_press((background::color(colors::SLATE_400), border::shadow_none())),
    )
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
    mut commands: Commands,
) {
    match event.event() {
        Action::Singleplayer => {
            next_state.set(ClientState::InGame);
            next_network_state.set(NetworkState::Singleplayer);
            commands.spawn(field_bundle(4));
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
    commands.spawn(Camera2d);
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
