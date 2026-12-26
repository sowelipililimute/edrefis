use crate::{
    scene::{
        game::ProfileSettings,
        ui::{button, text_scale},
    },
    state::NetworkState,
    ui::*,
};
use bevy::{
    input_focus::{AutoFocus, tab_navigation::TabIndex},
    prelude::*,
    text::{EditableText, TextCursorStyle, TextEditChange},
    ui_widgets::TextInput,
};

use crate::state::ClientState;

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(ClientState::Title), setup)
        .add_observer(update)
        .add_observer(on_username_input_init)
        .add_observer(on_username_input_change);
}

#[derive(Event, Clone, Debug)]
enum Action {
    Singleplayer,
    Multiplayer,
    Settings,
    Exit,
}

#[derive(Component, Clone, Debug)]
struct UsernameInput;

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

fn on_username_input_init(
    event: On<Add<UsernameInput>>,
    mut q_editable: Query<&mut EditableText>,
    profile: Res<ProfileSettings>,
) -> Result {
    let mut editable = q_editable.get_mut(event.entity)?;
    editable.editor.set_text(&profile.username);

    Ok(())
}

fn on_username_input_change(
    change: On<TextEditChange>,
    inputs: Query<&EditableText, With<UsernameInput>>,
    mut profile: ResMut<ProfileSettings>,
) {
    let Ok(input) = inputs.get(change.event_target()) else {
        return;
    };
    let username = input.value().to_string();
    if profile.username != username {
        profile.username = username;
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
                row(),
                spacing(4.),
                children![
                    (
                        button(),
                        text("start multiplayer game"),
                        events::on_activate(Action::Multiplayer)
                    ),
                    (text("username:"), font::color(colors::SLATE_900),),
                    (
                        TextInput,
                        EditableText {
                            max_characters: Some(16),
                            visible_width: Some(20.),
                            allow_newlines: false,
                            ..default()
                        },
                        UsernameInput,
                        TextCursorStyle::default(),
                        border::rounded(4.),
                        border::color(colors::SLATE_500),
                        border::width(1),
                        background::color(colors::SLATE_100),
                        border::shadow(colors::BLACK.with_alpha(0.05), (0., 1.), 0., 2.),
                        font::color(colors::SLATE_900),
                        font::size(text_scale(1)),
                        AutoFocus,
                        TabIndex(0),
                    )
                ]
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
