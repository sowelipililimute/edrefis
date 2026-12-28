use std::{collections::HashMap, f32::consts::FRAC_PI_2};

use crate::{
    graphics::assets::board_assets_loaded,
    scene::{
        game::ProfileSettings,
        loader::LoadingAssets,
        ui::{
            FOREGROUND, HANKEN_BASELINE, LOGO_SIZE, TITLE_TEXT, button, item_row, label, text_field,
        },
    },
    state::NetworkState,
    ui::*,
};
use bevy::{
    asset::AssetPath,
    ecs::system::SystemParam,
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

#[derive(SystemParam)]
struct ImageLoader<'w, 's> {
    data: Local<'s, HashMap<AssetPath<'static>, Handle<Image>>>,
    assets: Res<'w, AssetServer>,
    tracker: ResMut<'w, LoadingAssets>,
}

impl<'w, 's> ImageLoader<'w, 's> {
    fn load(&mut self, path: impl Into<AssetPath<'static>> + Copy) -> &Handle<Image> {
        self.data
            .entry(path.into())
            .or_insert_with(|| self.tracker.track(self.assets.load(path)))
    }
}

fn setup(mut commands: Commands, mut images: ImageLoader) {
    commands.spawn((
        DespawnOnExit(ClientState::Title),
        style(|node| {
            node.width = Val::Vw(100.);
            node.height = Val::Vh(100.);
        }),
        row(),
        background::image(images.load("gfx/title.png").clone()),
        children![
            (
                column(),
                spacing(4.),
                padding(10.),
                background::color(colors::BLACK.with_alpha(0.85)),
                children![
                    (
                        row(),
                        content_center(),
                        spacing(8.),
                        children![
                            (
                                image(images.load("gfx/logo.png").clone()),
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
            (
                width(px(48.)),
                background::gradient(
                    FRAC_PI_2,
                    [
                        (colors::BLACK.with_alpha(0.85), 0.),
                        (colors::BLACK.with_alpha(0.77), 25.),
                        (colors::BLACK.with_alpha(0.53), 50.),
                        (colors::BLACK.with_alpha(0.19), 75.),
                        (colors::TRANSPARENT, 100.),
                    ],
                ),
            )
        ],
    ));
}
