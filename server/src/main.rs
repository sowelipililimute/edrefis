use std::{
    env, fs,
    hash::{BuildHasher, RandomState},
    net::SocketAddr,
};

use bevy::{app::ScheduleRunnerPlugin, log::LogPlugin, prelude::*, state::app::StatesPlugin};
use lightyear::websocket::prelude::endpoint::ServerConfig;
use lightyear::{
    connection::network_target::TargetList,
    prelude::{server::*, *},
};
use logic::{
    field::{FieldSlot, FieldSlotOf, FieldSlots, field_bundle, field_slot_bundle, field_system},
    profile::{EndGame, Profile, SlotPlayer, StartDoubles, StartSolo},
    protocol::{DEV_CERT_DIGEST_PATH, ProtocolPlugin, tick_duration},
};

#[derive(Resource)]
struct GameSeed(u32);

fn main() -> AppExit {
    App::new()
        .add_plugins((
            MinimalPlugins.set(ScheduleRunnerPlugin::run_loop(tick_duration())),
            LogPlugin::default(),
            StatesPlugin,
            ServerPlugins {
                tick_duration: tick_duration(),
            },
            ProtocolPlugin,
        ))
        .insert_resource(GameSeed(RandomState::new().hash_one(()) as u32))
        .add_systems(Startup, listen)
        .add_systems(FixedUpdate, field_system)
        .add_systems(Update, spawn_players)
        .add_systems(Update, start_solo)
        .add_systems(Update, start_doubles)
        .add_systems(Update, end_game)
        .add_observer(on_endpoint_closed)
        .add_observer(enable_replication)
        .add_observer(on_slot_removed)
        .run()
}

fn load_identity(address: SocketAddr) -> Result<Identity> {
    match (
        env::var_os("EDREFIS_TLS_CERT"),
        env::var_os("EDREFIS_TLS_KEY"),
    ) {
        (Some(cert), Some(key)) => {
            let runtime = tokio::runtime::Builder::new_current_thread().build()?;
            let identity = runtime.block_on(Identity::load_pemfiles(cert, key))?;
            if identity.certificate_chain().as_slice().is_empty() {
                return Err("EDREFIS_TLS_CERT contains no certificates".into());
            }
            Ok(identity)
        }
        (None, None) if address.ip().is_loopback() => {
            let identity =
                Identity::self_signed(["localhost".to_owned(), address.ip().to_string()])?;
            let digest: String = identity.certificate_chain().as_slice()[0]
                .hash()
                .as_ref()
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect();
            info!("local certificate digest: {digest}");
            if let Err(error) = fs::write(DEV_CERT_DIGEST_PATH, &digest) {
                warn!("cannot write certificate digest to {DEV_CERT_DIGEST_PATH}: {error}");
            }
            Ok(identity)
        }
        _ => Err(
            "set both EDREFIS_TLS_CERT (full chain PEM) and EDREFIS_TLS_KEY (private key PEM)"
                .into(),
        ),
    }
}

fn start_endpoints(commands: &mut Commands) -> Result {
    let address: SocketAddr = env::args()
        .nth(1)
        .as_deref()
        .unwrap_or("127.0.0.1:8088")
        .parse()?;
    let certificate = load_identity(address)?;

    let socket_address = SocketAddr::from(([127, 0, 0, 1], address.port()));
    let config = ServerConfig::builder()
        .with_bind_address(socket_address)
        .with_no_encryption();
    let transport = commands
        .spawn((
            RawServer,
            LocalAddr(address),
            WebTransportEndpoint { certificate },
        ))
        .id();
    let socket = commands
        .spawn((LocalAddr(socket_address), WebSocketEndpoint { config }))
        .id();
    commands.trigger(Start { entity: transport });
    commands.trigger(LinkStart { entity: socket });
    Ok(())
}

fn listen(mut commands: Commands, mut exit: MessageWriter<AppExit>) {
    if let Err(err) = start_endpoints(&mut commands) {
        error!("cannot start server: {err}");
        exit.write(AppExit::error());
    }
}

fn on_endpoint_closed(
    event: On<Insert<Unlinked>>,
    endpoints: Query<(&LocalAddr, &Unlinked, Has<WebSocketEndpoint>), With<Endpoint>>,
    mut exit: MessageWriter<AppExit>,
) {
    if let Ok((addr, unlinked, socket)) = endpoints.get(event.entity)
        && let UnlinkReason::TransportError(reason) = &unlinked.reason
    {
        let protocol = if socket { "WebSocket" } else { "WebTransport" };
        error!("{protocol} failed at {}: {reason}", addr.0);
        exit.write(AppExit::error());
    }
}

fn enable_replication(
    link: On<Add<LinkOf>>,
    server: Single<Entity, With<RawServer>>,
    links: Query<&LinkOf>,
    mut commands: Commands,
) {
    let mut peer = commands.entity(link.entity);
    if links.get(link.entity).unwrap().endpoint != *server {
        peer.insert(LinkOf { endpoint: *server });
    }
    peer.insert(ReplicationSender);
}

#[derive(Component)]
struct LobbyPlayer(Entity);

fn start_solo(
    mut clients: Query<(
        Entity,
        &RemoteId,
        &LobbyPlayer,
        &mut MessageReceiver<StartSolo>,
    )>,
    slots: Query<&ControlledBy, With<FieldSlot>>,
    mut commands: Commands,
    seed: Res<GameSeed>,
) {
    for (uid, client, player, mut receiver) in &mut clients {
        let already_playing = slots.iter().any(|slot| slot.owner == uid);
        if receiver.receive().last().is_none() || already_playing {
            continue;
        }

        commands
            .spawn((
                field_bundle(10, 21, 1),
                Replicate::to_clients(NetworkTarget::All),
                PredictionTarget::to_clients(NetworkTarget::Single(client.0)),
                ControlledBy {
                    owner: uid,
                    lifetime: Lifetime::SessionBased,
                },
            ))
            .with_related::<FieldSlotOf>((
                field_slot_bundle(seed.0, 3),
                Replicate::to_clients(NetworkTarget::All),
                PredictionTarget::to_clients(NetworkTarget::Single(client.0)),
                ControlledBy {
                    owner: uid,
                    lifetime: Lifetime::SessionBased,
                },
                SlotPlayer(player.0),
            ));
    }
}

fn start_doubles(
    mut clients: Query<(
        Entity,
        &RemoteId,
        &LobbyPlayer,
        &mut MessageReceiver<StartDoubles>,
    )>,
    slots: Query<&ControlledBy, With<FieldSlot>>,
    mut commands: Commands,
    seed: Res<GameSeed>,
    lobby_players: Query<&ControlledBy, With<Profile>>,
    remote_ids: Query<&RemoteId>,
) {
    for (uid, client, player, mut receiver) in &mut clients {
        let Some(msg) = receiver.receive().last() else {
            continue;
        };
        let Ok(other_uid) = lobby_players.get(msg.0).map(|controlled| controlled.owner) else {
            continue;
        };
        let Ok(other_client) = remote_ids.get(other_uid) else {
            continue;
        };
        if other_uid == uid {
            continue;
        }
        let already_playing = slots
            .iter()
            .any(|slot| slot.owner == uid || slot.owner == other_uid);
        if already_playing {
            continue;
        }
        let both = NetworkTarget::Only(TargetList::<PeerId>::from_slice(&[
            client.0,
            other_client.0,
        ]));

        commands
            .spawn((
                field_bundle(14, 21, 1),
                Replicate::to_clients(NetworkTarget::All),
                PredictionTarget::to_clients(both.clone()),
            ))
            .with_related::<FieldSlotOf>((
                field_slot_bundle(seed.0, 3),
                Replicate::to_clients(NetworkTarget::All),
                PredictionTarget::to_clients(both.clone()),
                ControlledBy {
                    owner: uid,
                    lifetime: Lifetime::SessionBased,
                },
                SlotPlayer(player.0),
            ))
            .with_related::<FieldSlotOf>((
                field_slot_bundle(seed.0 + 1, 10),
                Replicate::to_clients(NetworkTarget::All),
                PredictionTarget::to_clients(both),
                ControlledBy {
                    owner: other_uid,
                    lifetime: Lifetime::SessionBased,
                },
                SlotPlayer(msg.0),
            ));
    }
}

fn end_game(
    mut clients: Query<(Entity, &mut MessageReceiver<EndGame>)>,
    slots: Query<(&ControlledBy, &FieldSlotOf)>,
    mut commands: Commands,
) {
    for (uid, mut receiver) in &mut clients {
        if receiver.receive().last().is_none() {
            continue;
        }
        let Some((_, slot_of)) = slots.iter().find(|slot| slot.0.owner == uid) else {
            continue;
        };

        commands
            .entity(slot_of.0)
            .despawn_related::<FieldSlots>()
            .despawn();
    }
}

fn on_slot_removed(
    slot: On<Remove<FieldSlotOf>>,
    slots: Query<&FieldSlotOf>,
    mut commands: Commands,
) {
    if let Ok(slot_of) = slots.get(slot.entity) {
        commands.entity(slot_of.0).try_despawn();
    }
}

fn spawn_players(
    mut clients: Query<
        (Entity, &RemoteId, &mut MessageReceiver<Profile>),
        (With<ClientOf>, Without<LobbyPlayer>),
    >,
    mut commands: Commands,
) {
    for (client, id, mut receiver) in &mut clients {
        let Some(profile) = receiver.receive().last() else {
            continue;
        };
        let username: String = profile
            .username
            .trim()
            .chars()
            .filter(|c| !c.is_control())
            .take(16)
            .collect();
        info!("{:?} joined as {username:?}", id.0);

        let id = commands
            .spawn((
                Profile { username },
                Replicate::to_clients(NetworkTarget::All),
                ControlledBy {
                    owner: client,
                    lifetime: Lifetime::SessionBased,
                },
            ))
            .id();
        commands.entity(client).insert(LobbyPlayer(id));

        // commands.entity(client).insert(Joined);
        // commands.entity(*field).with_related::<FieldSlotOf>((
        //     field_slot_bundle(seed.0, 3 + 7 * slots.count() as i32),
        //     Profile { username },
        //     Replicate::to_clients(NetworkTarget::All),
        //     PredictionTarget::to_clients(NetworkTarget::All),
        //     ControlledBy {
        //         owner: client,
        //         lifetime: Lifetime::SessionBased,
        //     },
        // ));
    }

    // let Ok(id) = clients.get(client.entity) else {
    //     return;
    // };
    // info!("{:?} joined", id.0);
    // commands.entity(*field).with_related::<FieldSlotOf>((
    //     field_slot_bundle(seed.0, 3 + 7 * slots.count() as i32),
    //     Replicate::to_clients(NetworkTarget::All),
    //     PredictionTarget::to_clients(NetworkTarget::All),
    //     ControlledBy {
    //         owner: client.entity,
    //         lifetime: Lifetime::SessionBased,
    //     },
    // ));
}
