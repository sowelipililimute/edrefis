use crate::{
    graphics::assets::{TitleAssets, board_assets_loaded},
    scene::{
        game::ProfileSettings,
        ui::{
            FOREGROUND, HANKEN_BASELINE, LOGO_SIZE, TITLE_TEXT, button, gradient_taper, item_row,
            label, screen_background, text_field,
        },
    },
    state::NetworkState,
    ui::*,
};
use bevy::{
    input_focus::{AutoFocus, tab_navigation::TabIndex},
    prelude::*,
    text::{EditableText, TextEditChange},
};

use crate::state::ClientState;

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(ClientState::Title), setup)
        .add_systems(
            Update,
            start_game
                .run_if(in_state(ClientState::Title))
                .run_if(resource_exists::<PendingGame>)
                .run_if(board_assets_loaded),
        )
        .add_observer(update)
        .add_observer(on_username_input_init)
        .add_observer(on_username_input_change);
}

#[derive(Event, Clone, Debug)]
enum Action {
    Singleplayer,
    Multiplayer,
    Settings,
    Discord,
    Exit,
}

#[derive(Resource)]
struct PendingGame(NetworkState);

#[derive(Component, Clone, Debug)]
struct UsernameInput;

fn update(
    event: On<Action>,
    mut next_state: ResMut<NextState<ClientState>>,
    mut exit: MessageWriter<AppExit>,
    mut commands: Commands,
) {
    match event.event() {
        Action::Singleplayer => {
            commands.insert_resource(PendingGame(NetworkState::Singleplayer));
        }
        Action::Multiplayer => {
            commands.insert_resource(PendingGame(NetworkState::Multiplayer));
        }
        Action::Settings => {
            next_state.set(ClientState::Options);
        }
        Action::Discord => {
            _ = webbrowser::open("https://discord.gg/FsSNvXHGsV");
        }
        Action::Exit => {
            exit.write(AppExit::Success);
        }
    }
}

fn start_game(
    mut commands: Commands,
    pending: Res<PendingGame>,
    mut next_state: ResMut<NextState<ClientState>>,
    mut next_network_state: ResMut<NextState<NetworkState>>,
) {
    next_state.set(ClientState::InGame);
    next_network_state.set(pending.0);
    commands.remove_resource::<PendingGame>();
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

fn setup(mut commands: Commands, assets: Res<TitleAssets>) {
    commands.spawn((
        DespawnOnExit(ClientState::Title),
        style(|node| {
            node.width = Val::Vw(100.);
            node.height = Val::Vh(100.);
        }),
        row(),
        background::image(assets.title.clone()),
        children![
            (
                column(),
                spacing(4.),
                screen_background(),
                children![
                    (
                        row(),
                        content_center(),
                        spacing(8.),
                        children![
                            (
                                image(assets.logo.clone()),
                                image_color(FOREGROUND),
                                height(px(LOGO_SIZE)),
                                width(px(LOGO_SIZE)),
                                style(|node| {
                                    node.margin.top = px(TITLE_TEXT * HANKEN_BASELINE - LOGO_SIZE);
                                }),
                            ),
                            (label("edrefis"), font::bold(), font::size(TITLE_TEXT)),
                        ]
                    ),
                    (
                        column(),
                        spacing(4.),
                        map_children![item_row;
                            (
                                button(),
                                text("start singleplayer game"),
                                events::on_activate(Action::Singleplayer),
                                AutoFocus,
                                TabIndex(0),
                            ),
                            (
                                row(),
                                spacing(4.),
                                children![
                                    (
                                        button(),
                                        text("start multiplayer game"),
                                        events::on_activate(Action::Multiplayer),
                                        TabIndex(1),
                                    ),
                                    (label("username:")),
                                    (text_field(), UsernameInput, TabIndex(2),)
                                ]
                            ),
                            (
                                button(),
                                text("settings"),
                                events::on_activate(Action::Settings),
                                TabIndex(3),
                            ),
                            (
                                button(),
                                text("join the discord"),
                                events::on_activate(Action::Discord),
                                TabIndex(4),
                            ),
                            (
                                button(),
                                text("exit"),
                                events::on_activate(Action::Exit),
                                TabIndex(5)
                            ),
                        ]
                    ),
                ],
            ),
            gradient_taper(),
        ],
    ));
}
