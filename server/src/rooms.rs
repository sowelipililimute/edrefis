use bevy::prelude::*;
use lightyear::{
    input::server::InputRebroadcaster,
    prelude::{Message, *},
};
use logic::{
    field::{FieldSlotOf, field_bundle, field_slot_bundle},
    input::FrameInputs,
    profile::{Profile, SlotPlayer},
    room::{
        ClaimSlot, CreateRoom, EndGame, JoinRoom, LeaveRoom, MemberOf, Members, PlayerOf, Players,
        ReleaseSlot, Room, StartGame, WatcherOf, Watchers,
    },
};

use crate::GameSeed;

#[derive(EntityEvent)]
pub struct MessageEvent<M: Message> {
    #[event_target]
    pub client: Entity,
    pub msg: M,
}

pub fn plugin(app: &mut App) {
    app.add_plugins(RoomPlugin)
        .add_systems(
            Update,
            (
                leave_room,
                create_room,
                join_room,
                receive_events::<ClaimSlot>,
                receive_events::<ReleaseSlot>,
                update_occupancy,
                receive_events::<EndGame>,
                receive_events::<StartGame>,
            )
                .chain(),
        )
        .add_observer(on_member_inserted)
        .add_observer(on_member_removed)
        .add_observer(on_members_emptied)
        .add_observer(on_claim_slot)
        .add_observer(on_release_slot)
        .add_observer(on_profile_joined)
        .add_observer(on_start_game)
        .add_observer(on_end_game)
        .add_observer(on_player_removed);
}

fn receive_events<M: Message>(
    mut clients: Query<(Entity, &mut MessageReceiver<M>)>,
    mut commands: Commands,
) {
    for (client_uid, mut receiver) in &mut clients {
        for msg in receiver.receive() {
            commands.trigger(MessageEvent {
                client: client_uid,
                msg,
            });
        }
    }
}

#[derive(Component)]
pub struct LightyearRoom(RoomId);

fn on_member_inserted(
    event: On<Insert<MemberOf>>,
    q_member_of: Query<&MemberOf>,
    q_profiles: Query<(Entity, &ControlledBy), With<Profile>>,
    q_rooms: Query<&LightyearRoom>,
    mut commands: Commands,
) -> Result {
    let room_uid = q_member_of.get(event.entity)?.0;
    let lightyear_room = q_rooms.get(room_uid)?;

    commands.entity(event.entity).insert((
        Rooms::single(lightyear_room.0),
        InputRebroadcaster::<FrameInputs>::Room(lightyear_room.0),
    ));

    for (profile, controlled) in &q_profiles {
        if controlled.owner == event.entity {
            commands
                .entity(profile)
                .remove::<PlayerOf>()
                .insert((Rooms::single(lightyear_room.0), WatcherOf(room_uid)));
        }
    }

    Ok(())
}

fn on_member_removed(
    event: On<Remove<MemberOf>>,
    mut commands: Commands,
    q_profiles: Query<(Entity, &ControlledBy), With<Profile>>,
) {
    commands.entity(event.entity).try_insert(Rooms::default());
    for (profile, controlled) in &q_profiles {
        if controlled.owner == event.entity {
            commands
                .entity(profile)
                .try_remove::<(PlayerOf, WatcherOf)>()
                .try_insert(Rooms::default());
        }
    }
}

fn on_members_emptied(event: On<Remove<Members>>, mut commands: Commands) {
    commands.entity(event.entity).try_despawn();
}

fn create_room(
    mut clients: Query<(Entity, &RemoteId, &mut MessageReceiver<CreateRoom>), Without<MemberOf>>,
    mut commands: Commands,
    mut allocator: ResMut<RoomAllocator>,
) {
    for (client_uid, remote_id, mut receiver) in &mut clients {
        let Some(msg) = receiver.receive().last() else {
            continue;
        };

        let room_name: String = msg
            .name
            .trim()
            .chars()
            .filter(|c| !c.is_control())
            .take(16)
            .collect();
        info!("{:?} created room {room_name:?}", remote_id);

        let room = allocator.allocate();

        commands
            .spawn((
                LightyearRoom(room),
                Replicate::to_clients(NetworkTarget::All),
                Room {
                    name: room_name,
                    player_capacity: msg.player_capacity.clamp(1, 8),
                    playing: 0,
                    watching: 0,
                },
            ))
            .add_related::<MemberOf>(&[client_uid]);
    }
}

fn join_room(
    mut q_clients: Query<(Entity, &RemoteId, &mut MessageReceiver<JoinRoom>), Without<MemberOf>>,
    q_room: Query<(Entity, &Room)>,
    mut commands: Commands,
) {
    for (client_uid, remote_id, mut receiver) in &mut q_clients {
        let Some(msg) = receiver.receive().last() else {
            continue;
        };

        let Ok((room_uid, room_metadata)) = q_room.get(msg.room) else {
            continue;
        };

        commands
            .entity(room_uid)
            .add_related::<MemberOf>(&[client_uid]);

        info!("{:?} joined room {:?}", remote_id, room_metadata.name);
    }
}

fn leave_room(
    mut q_clients: Query<(
        Entity,
        &RemoteId,
        &MemberOf,
        &mut MessageReceiver<LeaveRoom>,
    )>,
    q_room: Query<(Entity, &Room)>,
    mut commands: Commands,
) {
    for (client_uid, remote_id, member_of, mut receiver) in &mut q_clients {
        if receiver.receive().last().is_none() {
            continue;
        };

        let Ok((room_uid, room_metadata)) = q_room.get(member_of.0) else {
            continue;
        };

        commands
            .entity(room_uid)
            .remove_related::<MemberOf>(&[client_uid]);

        info!("{:?} left room {:?}", remote_id, room_metadata.name);
    }
}

fn update_occupancy(mut rooms: Query<(&mut Room, Option<&Players>, Option<&Watchers>)>) {
    for (mut room, players, watchers) in &mut rooms {
        let playing = players.map_or(0, |it| it.len()) as u8;
        let watching = watchers.map_or(0, |it| it.len()).min(255) as u8;
        if (room.playing, room.watching) != (playing, watching) {
            room.playing = playing;
            room.watching = watching;
        }
    }
}

fn on_claim_slot(
    on: On<MessageEvent<ClaimSlot>>,
    q_profile: Query<&ControlledBy, With<WatcherOf>>,
    q_client: Query<&MemberOf>,
    q_room: Query<(Entity, &Room, Option<&Players>)>,
    mut commands: Commands,
) {
    if !q_profile
        .get(on.msg.me)
        .is_ok_and(|profile| profile.owner == on.client)
    {
        return;
    }
    let Ok((room_uid, room, players)) = q_client.get(on.client).and_then(|it| q_room.get(it.0))
    else {
        return;
    };

    if players.map(|it| it.len()).unwrap_or(0) >= room.player_capacity as usize {
        return;
    }

    commands
        .entity(on.msg.me)
        .remove::<WatcherOf>()
        .insert(PlayerOf(room_uid));
}

fn on_release_slot(
    on: On<MessageEvent<ReleaseSlot>>,
    q_profile: Query<&ControlledBy, With<PlayerOf>>,
    q_client: Query<&MemberOf>,
    q_room: Query<Entity, With<Room>>,
    mut commands: Commands,
) {
    if !q_profile
        .get(on.msg.me)
        .is_ok_and(|profile| profile.owner == on.client)
    {
        return;
    }
    let Ok(room_uid) = q_client.get(on.client).and_then(|it| q_room.get(it.0)) else {
        return;
    };

    commands
        .entity(on.msg.me)
        .remove::<PlayerOf>()
        .insert(WatcherOf(room_uid));
}

fn on_profile_joined(
    on: On<Add<Profile>>,
    q_profile: Query<&ControlledBy>,
    q_client: Query<&MemberOf>,
    q_room: Query<&LightyearRoom>,
    mut commands: Commands,
) {
    let Ok(member_of) = q_profile
        .get(on.entity)
        .and_then(|controlled_by| q_client.get(controlled_by.owner))
    else {
        return;
    };
    let Ok(lightyear_room) = q_room.get(member_of.0) else {
        return;
    };

    commands
        .entity(on.entity)
        .insert((Rooms::single(lightyear_room.0), WatcherOf(member_of.0)));
}

fn on_start_game(
    on: On<MessageEvent<StartGame>>,
    q_profile: Query<&ControlledBy, With<PlayerOf>>,
    q_peer_id: Query<&RemoteId>,
    q_player_of: Query<&PlayerOf>,
    q_slot_player: Query<&SlotPlayer>,
    q_room: Query<&LightyearRoom>,
    seed: Res<GameSeed>,
    mut commands: Commands,
) {
    if !q_profile
        .get(on.msg.me())
        .is_ok_and(|profile| profile.owner == on.client)
    {
        return;
    }

    let Ok(lightyear_room) = q_player_of
        .get(on.msg.me())
        .and_then(|player_of| q_room.get(player_of.0))
    else {
        return;
    };
    let rooms = Rooms::single(lightyear_room.0);

    let Some(spec) = on.msg.spec(
        |seat_uid| q_player_of.get(seat_uid).map(|it| it.0).ok(),
        |seat_uid| q_slot_player.iter().any(|slot| slot.0 == seat_uid),
    ) else {
        return;
    };

    let predictors = NetworkTarget::Only(
        spec.slots
            .iter()
            .map(|it| {
                q_profile
                    .get(it.player)
                    .and_then(|it| q_peer_id.get(it.owner))
                    .unwrap()
                    .0
            })
            .collect(),
    );

    commands
        .spawn((
            field_bundle(spec.cols, 21, 1, spec.clear_delay, 30),
            Replicate::to_clients(NetworkTarget::All),
            PredictionTarget::to_clients(predictors.clone()),
            rooms.clone(),
        ))
        .with_related_entities::<FieldSlotOf>(|field| {
            for slot in &spec.slots {
                let client_uid = q_profile.get(slot.player).unwrap().owner;

                field.spawn((
                    field_slot_bundle(seed.0 + slot.seed_offset, slot.spawn_x),
                    Replicate::to_clients(NetworkTarget::All),
                    PredictionTarget::to_clients(predictors.clone()),
                    ControlledBy {
                        owner: client_uid,
                        lifetime: Lifetime::SessionBased,
                    },
                    SlotPlayer(slot.player),
                    rooms.clone(),
                ));
            }
        });
}

fn on_end_game(
    on: On<MessageEvent<EndGame>>,
    q_profile: Query<&ControlledBy, With<PlayerOf>>,
    q_slots: Query<(&SlotPlayer, &FieldSlotOf)>,
    mut commands: Commands,
) {
    if q_profile
        .get(on.msg.me)
        .is_ok_and(|profile| profile.owner == on.client)
    {
        end_game_of(on.msg.me, &q_slots, &mut commands);
    }
}

fn on_player_removed(
    on: On<Remove<PlayerOf>>,
    q_slots: Query<(&SlotPlayer, &FieldSlotOf)>,
    mut commands: Commands,
) {
    end_game_of(on.entity, &q_slots, &mut commands);
}

fn end_game_of(
    profile: Entity,
    q_slots: &Query<(&SlotPlayer, &FieldSlotOf)>,
    commands: &mut Commands,
) {
    if let Some((_, slot_of)) = q_slots.iter().find(|(player, _)| player.0 == profile) {
        commands.entity(slot_of.0).try_despawn();
    }
}
