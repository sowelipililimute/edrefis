use std::mem::discriminant;

use bevy::prelude::*;
use bevy_enhanced_input::prelude::*;
use lightyear::prelude::{Message, client::*, *};
use logic::{
    input::Input,
    profile::{Profile, SlotPlayer},
    room::{
        ClaimSlot, EndGame, LeaveRoom, PlayerOf, ReleaseSlot, RoomChannel, StartGame, WatcherOf,
    },
};

use crate::{
    input::{BoundInput, Pause},
    scene::{
        directional_navigation::SeatNode,
        seats::Seat,
        ui::{button, item_padding, label, screen_background},
    },
    state::ClientState,
    ui::{
        column,
        events::{Activated, on_activate},
        text,
    },
};

#[derive(PartialEq)]
enum Status {
    Watching,
    Idle,
    ChoosingPartner(Vec<(String, Entity)>),
    Playing,
}

#[derive(Component, PartialEq)]
struct SeatMenu {
    seat: Entity,
    me: Entity,
    status: Status,
}

#[derive(Component)]
struct ChoosingPartner;

#[derive(Clone, Copy)]
struct ChoosePartner {
    me: Entity,
    open: bool,
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, sync_menus.run_if(in_state(ClientState::InGame)))
        .add_observer(add_pause_action)
        .add_observer(on_pause)
        .add_observer(on_choose_partner)
        .add_observer(send::<ClaimSlot>)
        .add_observer(send::<ReleaseSlot>)
        .add_observer(send::<StartGame>)
        .add_observer(send::<EndGame>)
        .add_observer(send::<LeaveRoom>);
}

fn add_pause_action(seat: On<Add<Seat>>, mut commands: Commands) {
    commands
        .entity(seat.entity)
        .with_related::<ActionOf<Seat>>((Action::<Pause>::new(), BoundInput(Input::Start)));
}

fn sync_menus(
    profiles: Query<
        (Entity, &Profile, Has<PlayerOf>, Has<ChoosingPartner>),
        (With<Controlled>, Or<(With<PlayerOf>, With<WatcherOf>)>),
    >,
    players: Query<(Entity, &Profile), With<PlayerOf>>,
    seats: Query<(Entity, &Seat)>,
    slots: Query<&SlotPlayer>,
    menus: Query<(Entity, &SeatMenu, &Visibility)>,
    mut commands: Commands,
) {
    let is_playing = |player| slots.iter().any(|slot| slot.0 == player);

    let mut wanted = Vec::new();
    for (me, profile, has_slot, choosing) in &profiles {
        let Some((seat, _)) = seats.iter().find(|(_, seat)| seat.id == profile.seat) else {
            continue;
        };
        let status = if is_playing(me) {
            Status::Playing
        } else if has_slot && choosing {
            let mut partners: Vec<_> = players
                .iter()
                .filter(|(player, _)| *player != me && !is_playing(*player))
                .map(|(player, profile)| (player_name(profile), player))
                .collect();
            partners.sort();
            Status::ChoosingPartner(partners)
        } else if has_slot {
            Status::Idle
        } else {
            Status::Watching
        };
        if choosing && !matches!(status, Status::ChoosingPartner(_)) {
            commands.entity(me).remove::<ChoosingPartner>();
        }
        wanted.push((profile.seat.0, SeatMenu { seat, me, status }));
    }

    for (entity, menu, _) in &menus {
        if !wanted.iter().any(|(_, it)| it == menu) {
            commands.entity(entity).despawn();
        }
    }
    for (id, menu) in wanted {
        if menus.iter().any(|(_, it, _)| *it == menu) {
            continue;
        }
        let refreshed = menus.iter().find(|(_, old, _)| {
            old.me == menu.me && discriminant(&old.status) == discriminant(&menu.status)
        });
        let visibility = match refreshed {
            Some((_, _, visibility)) => *visibility,
            None if menu.status == Status::Playing => Visibility::Hidden,
            None => Visibility::Inherited,
        };
        spawn_menu(&mut commands, id, menu, visibility);
    }
}

fn player_name(profile: &Profile) -> String {
    let name = if profile.username.is_empty() {
        "unnamed"
    } else {
        &profile.username
    };
    match profile.seat.0 {
        0 => name.into(),
        seat => format!("{name} #{seat}"),
    }
}

fn spawn_menu(commands: &mut Commands, id: u8, menu: SeatMenu, visibility: Visibility) {
    let (seat, me) = (menu.seat, menu.me);
    commands
        .spawn((
            DespawnOnExit(ClientState::InGame),
            visibility,
            Node {
                position_type: PositionType::Absolute,
                bottom: px(0),
                left: px(id as f32 * 200.),
                width: px(200.),
                ..default()
            },
            column(),
            screen_background(),
        ))
        .with_children(|parent| {
            parent.spawn(label(format!("Player {id}")));
            match &menu.status {
                Status::Watching => {
                    parent.spawn(item(seat, "join in", ClaimSlot { me }));
                    parent.spawn(item(seat, "leave room", LeaveRoom));
                }
                Status::Idle => {
                    parent.spawn(item(seat, "start", StartGame::Solo { me }));
                    parent.spawn(item(seat, "play doubles", ChoosePartner { me, open: true }));
                    parent.spawn(item(seat, "leave slot", ReleaseSlot { me }));
                    parent.spawn(item(seat, "leave room", LeaveRoom));
                }
                Status::ChoosingPartner(partners) => {
                    if partners.is_empty() {
                        parent.spawn((label("nobody available"), item_padding()));
                    }
                    for (name, opponent) in partners {
                        let opponent = *opponent;
                        parent.spawn(item(seat, name, StartGame::Doubles { me, opponent }));
                    }
                    parent.spawn(item(seat, "back", ChoosePartner { me, open: false }));
                }
                Status::Playing => {
                    parent.spawn(item(seat, "end game", EndGame { me }));
                }
            }
        })
        .insert(menu);
}

fn item(seat: Entity, name: &str, msg: impl Clone + Send + Sync + 'static) -> impl Bundle {
    (button(), text(name), on_activate(msg), SeatNode(seat))
}

fn send<M: Message + Clone>(
    activated: On<Activated<M>>,
    mut sender: Single<&mut MessageSender<M>, (With<RawClient>, With<Connected>)>,
) {
    sender.send::<RoomChannel>(activated.message.clone());
}

fn on_choose_partner(choose: On<Activated<ChoosePartner>>, mut commands: Commands) {
    let mut me = commands.entity(choose.message.me);
    if choose.message.open {
        me.insert(ChoosingPartner);
    } else {
        me.remove::<ChoosingPartner>();
    }
}

fn on_pause(pause: On<Complete<Pause>>, mut menus: Query<(&SeatMenu, &mut Visibility)>) {
    for (menu, mut visibility) in &mut menus {
        if menu.seat == pause.context {
            visibility.toggle_inherited_hidden();
        }
    }
}
