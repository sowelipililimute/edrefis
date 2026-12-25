use std::{
    env,
    hash::{BuildHasher, RandomState},
    net::SocketAddr,
};

use bevy::{app::ScheduleRunnerPlugin, log::LogPlugin, prelude::*, state::app::StatesPlugin};
use lightyear::prelude::{server::*, *};
use logic::{
    field::{field_bundle, field_system},
    protocol::{ProtocolPlugin, tick_duration},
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
        .add_observer(on_endpoint_closed)
        .add_observer(enable_replication)
        .add_observer(spawn_player)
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
            Ok(identity)
        }
        _ => Err(
            "set both EDREFIS_TLS_CERT (full chain PEM) and EDREFIS_TLS_KEY (private key PEM)"
                .into(),
        ),
    }
}

fn server_bundle() -> Result<impl Bundle> {
    let address: SocketAddr = env::args()
        .nth(1)
        .as_deref()
        .unwrap_or("127.0.0.1:8088")
        .parse()?;
    let certificate = load_identity(address)?;

    Ok((
        RawServer,
        LocalAddr(address),
        WebTransportEndpoint { certificate },
    ))
}

fn listen(mut commands: Commands, mut exit: MessageWriter<AppExit>) {
    let bundle = match server_bundle() {
        Ok(bundle) => bundle,
        Err(err) => {
            error!("cannot start server: {err}");
            exit.write(AppExit::error());
            return;
        }
    };
    let server = commands.spawn(bundle).id();
    commands.trigger(Start { entity: server });
}

fn on_endpoint_closed(
    event: On<Insert<Unlinked>>,
    endpoints: Query<(&LocalAddr, &Unlinked), With<RawServer>>,
    mut exit: MessageWriter<AppExit>,
) {
    if let Ok((addr, unlinked)) = endpoints.get(event.entity)
        && let UnlinkReason::TransportError(reason) = &unlinked.reason
    {
        error!("WebTransport failed at {}: {reason}", addr.0);
        exit.write(AppExit::error());
    }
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
