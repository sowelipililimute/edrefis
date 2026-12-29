use std::{
    env, fs,
    hash::{BuildHasher, RandomState},
    net::SocketAddr,
};

use bevy::{app::ScheduleRunnerPlugin, log::LogPlugin, prelude::*, state::app::StatesPlugin};
use lightyear::{
    input::server::InputValidationAppExt,
    prelude::{input::native::NativeStateSequence, server::*, *},
};
use lightyear::{
    input::server::authorize_controlled_targets, websocket::prelude::endpoint::ServerConfig,
};
use logic::{
    field::{FieldSlotOf, field_system},
    input::FrameInputs,
    profile::{Join, Profile},
    protocol::{DEV_CERT_DIGEST_PATH, ProtocolPlugin, tick_duration},
};

mod rooms;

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
        .add_systems(FixedUpdate, field_system::<()>)
        .add_systems(Update, spawn_players)
        .add_input_validator(authorize_controlled_targets::<NativeStateSequence<FrameInputs>>)
        .add_observer(on_endpoint_closed)
        .add_observer(enable_replication)
        .add_observer(on_slot_removed)
        .add_plugins(rooms::plugin)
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
    existing_profiles: Query<(&Profile, &ControlledBy)>,
    mut clients: Query<(Entity, &RemoteId, &mut MessageReceiver<Join>), With<ClientOf>>,
    mut commands: Commands,
) {
    for (client, id, mut receiver) in &mut clients {
        for join in receiver.receive() {
            if existing_profiles
                .iter()
                .any(|it| it.0.seat == join.seat && it.1.owner == client)
            {
                continue;
            }

            let username: String = join
                .username
                .trim()
                .chars()
                .filter(|c| !c.is_control())
                .take(16)
                .collect();
            info!("{:?} joined as {username:?}", id.0);

            commands.spawn((
                Profile {
                    seat: join.seat,
                    username,
                },
                Replicate::to_clients(NetworkTarget::All),
                Rooms::default(),
                ControlledBy {
                    owner: client,
                    lifetime: Lifetime::SessionBased,
                },
            ));
        }
    }
}
