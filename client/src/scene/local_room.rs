use bevy::prelude::*;
use lightyear::prelude::{Controlled, Predicted};
use logic::{
    field::{FieldSlotOf, field_bundle, field_slot_bundle},
    profile::{Profile, SlotPlayer},
    room::{ClaimSlot, EndGame, LeaveRoom, PlayerOf, ReleaseSlot, Room, StartGame, WatcherOf},
};

use crate::{
    scene::{game::ProfileSettings, seats::Seat, ui::header},
    state::{ClientState, SessionState},
    ui::events::Activated,
};

#[derive(Component)]
struct LocalRoom;

#[derive(Component)]
struct JoinPrompt;

pub fn plugin(app: &mut App) {
    let local = in_state(SessionState::Local);
    app.add_systems(OnEnter(SessionState::Local), open_room)
        .add_systems(Update, add_players.run_if(local.clone()))
        .add_observer(on_claim_slot.run_if(local.clone()))
        .add_observer(on_release_slot.run_if(local.clone()))
        .add_observer(on_start_game.run_if(local.clone()))
        .add_observer(on_end_game.run_if(local.clone()))
        .add_observer(on_leave_room.run_if(local));
}

fn open_room(mut commands: Commands) {
    commands.spawn((
        LocalRoom,
        Room {
            name: "local".into(),
            player_capacity: u8::MAX,
            playing: 0,
            watching: 0,
        },
        DespawnOnExit(SessionState::Local),
    ));
    commands.spawn((
        JoinPrompt,
        DespawnOnExit(SessionState::Local),
        Node {
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![header("press any button to join")],
    ));
}

fn add_players(
    seats: Query<&Seat>,
    profiles: Query<&Profile>,
    room: Single<Entity, With<LocalRoom>>,
    prompts: Query<Entity, With<JoinPrompt>>,
    settings: Res<ProfileSettings>,
    mut commands: Commands,
) {
    for seat in &seats {
        if profiles.iter().any(|profile| profile.seat == seat.id) {
            continue;
        }
        commands.spawn((
            Profile {
                seat: seat.id,
                username: settings.username.clone(),
            },
            PlayerOf(*room),
            Controlled,
            DespawnOnExit(SessionState::Local),
        ));
        for prompt in &prompts {
            commands.entity(prompt).try_despawn();
        }
    }
}

fn on_claim_slot(
    claim: On<Activated<ClaimSlot>>,
    room: Single<Entity, With<LocalRoom>>,
    mut commands: Commands,
) {
    commands
        .entity(claim.message.me)
        .remove::<WatcherOf>()
        .insert(PlayerOf(*room));
}

fn on_release_slot(
    release: On<Activated<ReleaseSlot>>,
    room: Single<Entity, With<LocalRoom>>,
    mut commands: Commands,
) {
    commands
        .entity(release.message.me)
        .remove::<PlayerOf>()
        .insert(WatcherOf(*room));
}

fn on_start_game(
    start: On<Activated<StartGame>>,
    players: Query<&PlayerOf>,
    slots: Query<&SlotPlayer>,
    mut commands: Commands,
) {
    let Some(spec) = start.message.spec(
        |player| players.get(player).map(|it| it.0).ok(),
        |player| slots.iter().any(|slot| slot.0 == player),
    ) else {
        return;
    };

    commands
        .spawn((
            field_bundle(spec.cols, 21, 1, spec.clear_delay, 30),
            DespawnOnExit(SessionState::Local),
            Predicted,
        ))
        .with_related_entities::<FieldSlotOf>(|field| {
            for slot in spec.slots {
                field.spawn((
                    field_slot_bundle(4 + slot.seed_offset, slot.spawn_x),
                    Controlled,
                    SlotPlayer(slot.player),
                ));
            }
        });
}

fn on_end_game(
    end: On<Activated<EndGame>>,
    slots: Query<(&SlotPlayer, &FieldSlotOf)>,
    mut commands: Commands,
) {
    if let Some((_, field)) = slots.iter().find(|(slot, _)| slot.0 == end.message.me) {
        commands.entity(field.0).despawn();
    }
}

fn on_leave_room(_: On<Activated<LeaveRoom>>, mut next_state: ResMut<NextState<ClientState>>) {
    next_state.set(ClientState::Title);
}
