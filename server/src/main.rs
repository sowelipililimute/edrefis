use std::{
    fs,
    hash::{BuildHasher, RandomState},
    net::SocketAddr,
};

use bevy::{app::ScheduleRunnerPlugin, log::LogPlugin, prelude::*, state::app::StatesPlugin};
use lightyear::prelude::{server::*, *};
use logic::{
    field::{field_bundle, field_system},
    protocol::{
        DEFAULT_ADDRESS, DEV_CERT_DIGEST_PATH, DEV_PRIVATE_KEY, MAX_PLAYERS, PROTOCOL_ID,
        ProtocolPlugin, tick_duration,
    },
};

#[derive(Resource)]
struct GameSeed(u32);

fn main() {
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
        .add_observer(enable_replication)
        .add_observer(spawn_player)
        .run();
}

fn listen(mut commands: Commands) -> Result {
    let address: SocketAddr = std::env::args()
        .nth(1)
        .as_deref()
        .unwrap_or(DEFAULT_ADDRESS)
        .parse()?;

    let certificate = Identity::self_signed([
        "localhost".to_string(),
        "127.0.0.1".to_string(),
        address.ip().to_string(),
    ])?;
    let digest: String = certificate.certificate_chain().as_slice()[0]
        .hash()
        .as_ref()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    fs::write(DEV_CERT_DIGEST_PATH, &digest)?;
    info!("certificate digest: {digest}");

    let server = commands
        .spawn((
            NetcodeServer::new(NetcodeConfig {
                max_clients: MAX_PLAYERS,
                protocol_id: PROTOCOL_ID,
                private_key: DEV_PRIVATE_KEY,
                server_addr_check: false,
                ..default()
            }),
            LocalAddr(address),
            WebTransportEndpoint { certificate },
        ))
        .id();
    commands.trigger(Start { entity: server });
    Ok(())
}

fn enable_replication(link: On<Add<LinkOf>>, mut commands: Commands) {
    commands.entity(link.entity).insert(ReplicationSender);
}

fn spawn_player(
    client: On<Add<Connected>>,
    clients: Query<&RemoteId, With<ClientOf>>,
    seed: Res<GameSeed>,
    mut commands: Commands,
) {
    let Ok(id) = clients.get(client.entity) else {
        return;
    };
    info!("{:?} joined", id.0);
    commands.spawn((
        field_bundle(seed.0),
        Replicate::to_clients(NetworkTarget::All),
        PredictionTarget::to_clients(NetworkTarget::All),
        ControlledBy {
            owner: client.entity,
            lifetime: Lifetime::SessionBased,
        },
    ));
}
