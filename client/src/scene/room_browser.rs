use bevy::{input_focus::AutoFocus, prelude::*, text::EditableText};
use lightyear::prelude::{client::*, *};
use logic::{
    profile::Profile,
    room::{CreateRoom, JoinRoom, Room, RoomChannel},
};

use crate::{
    scene::{
        game::ProfileSettings,
        ui::{
            button, gradient_taper, header, item_padding, item_row, label, screen_background,
            text_field,
        },
    },
    state::{ClientState, SessionState},
    ui::{events::Activated, *},
};

const PLAYER_CAPACITY: u8 = 4;

#[derive(Component)]
struct RoomBrowser;

#[derive(Component)]
struct RoomList;

#[derive(Component)]
struct EmptyNotice;

#[derive(Component)]
struct RoomNameInput;

#[derive(Component)]
struct RoomRow(Entity);

#[derive(Component)]
struct RoomButton(Entity);

#[derive(Clone, Debug)]
enum Action {
    Create,
    Join(Entity),
    Back,
}

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (
            toggle_browser,
            sync_rows,
            update_labels,
            toggle_empty_notice,
        )
            .chain()
            .run_if(in_state(SessionState::Online)),
    )
    .add_observer(on_action)
    .add_observer(on_name_input_added);
}

fn toggle_browser(
    clients: Query<(), (With<RawClient>, With<Connected>)>,
    my_profiles: Query<(), (With<Profile>, With<Controlled>)>,
    browsers: Query<Entity, With<RoomBrowser>>,
    mut commands: Commands,
) {
    let wanted = !clients.is_empty() && my_profiles.is_empty();

    if wanted && browsers.is_empty() {
        spawn_browser(&mut commands);
    } else if !wanted {
        for browser in &browsers {
            commands.entity(browser).despawn();
        }
    }
}

fn spawn_browser(commands: &mut Commands) {
    commands.spawn((
        RoomBrowser,
        DespawnOnExit(SessionState::Online),
        style(|node| {
            node.width = Val::Vw(100.);
            node.height = Val::Vh(100.);
        }),
        row(),
        children![
            (
                column(),
                spacing(4.),
                screen_background(),
                children![
                    header("rooms"),
                    item_row((
                        row(),
                        spacing(4.),
                        children![
                            (
                                button(),
                                text("create room"),
                                events::on_activate(Action::Create),
                                AutoFocus,
                            ),
                            label("name:"),
                            (text_field(), RoomNameInput),
                        ],
                    )),
                    item_row((
                        button(),
                        text("back to title"),
                        events::on_activate(Action::Back),
                    )),
                    (EmptyNotice, label("no rooms yet"), item_padding()),
                    (RoomList, column(), spacing(4.)),
                ],
            ),
            gradient_taper(),
        ],
    ));
}

fn sync_rows(
    rooms: Query<Entity, With<Room>>,
    rows: Query<(Entity, &RoomRow)>,
    lists: Query<Entity, With<RoomList>>,
    mut commands: Commands,
) {
    for (row, room) in &rows {
        if !rooms.contains(room.0) {
            commands.entity(row).despawn();
        }
    }

    for list in &lists {
        for room in &rooms {
            if rows.iter().any(|(_, row)| row.0 == room) {
                continue;
            }
            commands.entity(list).with_child((
                RoomRow(room),
                item_row((
                    RoomButton(room),
                    button(),
                    text(""),
                    events::on_activate(Action::Join(room)),
                )),
            ));
        }
    }
}

fn update_labels(rooms: Query<&Room>, mut buttons: Query<(&RoomButton, &mut Text)>) {
    for (button, mut text) in &mut buttons {
        if let Ok(room) = rooms.get(button.0) {
            text.set_if_neq(Text(room_label(room)));
        }
    }
}

fn room_label(room: &Room) -> String {
    let name = if room.name.is_empty() {
        "unnamed room"
    } else {
        &room.name
    };
    let mut label = format!("{name} - {}/{} playing", room.playing, room.player_capacity);
    if room.watching > 0 {
        label += &format!(", {} watching", room.watching);
    }
    label
}

fn toggle_empty_notice(
    rooms: Query<(), With<Room>>,
    mut notices: Query<&mut Node, With<EmptyNotice>>,
) {
    let display = if rooms.is_empty() {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut notices {
        if node.display != display {
            node.display = display;
        }
    }
}

fn on_name_input_added(
    event: On<Add<RoomNameInput>>,
    mut inputs: Query<&mut EditableText>,
    profile: Res<ProfileSettings>,
) -> Result {
    inputs
        .get_mut(event.entity)?
        .editor
        .set_text(&profile.username);
    Ok(())
}

fn on_action(
    action: On<Activated<Action>>,
    mut client: Single<
        (&mut MessageSender<CreateRoom>, &mut MessageSender<JoinRoom>),
        (With<RawClient>, With<Connected>),
    >,
    name_input: Option<Single<&EditableText, With<RoomNameInput>>>,
    mut next_state: ResMut<NextState<ClientState>>,
) {
    match action.event().message {
        Action::Create => {
            let name = name_input.map_or_else(String::new, |input| input.value().to_string());
            client.0.send::<RoomChannel>(CreateRoom {
                name,
                player_capacity: PLAYER_CAPACITY,
            });
        }
        Action::Join(room) => client.1.send::<RoomChannel>(JoinRoom { room }),
        Action::Back => next_state.set(ClientState::Title),
    }
}
