use std::{
    env, fs,
    hash::{BuildHasher, RandomState},
    net::{Ipv4Addr, SocketAddr},
};

use bevy::prelude::*;
use lightyear::prelude::{client::*, *};
use logic::protocol::{
    DEFAULT_ADDRESS, DEV_CERT_DIGEST_PATH, DEV_PRIVATE_KEY, PROTOCOL_ID, ProtocolPlugin,
    tick_duration,
};

pub struct NetPlugin;

impl Plugin for NetPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            ClientPlugins {
                tick_duration: tick_duration(),
            },
            ProtocolPlugin,
        ))
        .add_systems(Startup, connect)
        .add_observer(report_disconnect);
    }
}

fn connect(mut commands: Commands) -> Result {
    let server_addr: SocketAddr = env::var("EDREFIS_SERVER")
        .as_deref()
        .unwrap_or(DEFAULT_ADDRESS)
        .parse()?;
    let certificate_digest = match env::var("EDREFIS_CERT_DIGEST") {
        Ok(digest) => digest,
        Err(_) => fs::read_to_string(DEV_CERT_DIGEST_PATH).map_err(|error| {
            format!(
                "no certificate digest at {DEV_CERT_DIGEST_PATH}, is the server running? {error}"
            )
        })?,
    };

    let auth = Authentication::Manual {
        server_addr,
        client_id: RandomState::new().hash_one(()),
        private_key: DEV_PRIVATE_KEY,
        protocol_id: PROTOCOL_ID,
    };
    let client = commands
        .spawn((
            NetcodeClient::new(auth, NetcodeConfig::default())?,
            LocalAddr((Ipv4Addr::UNSPECIFIED, 0).into()),
            PeerAddr(server_addr),
            ReplicationReceiver,
            WebTransportClientIo {
                certificate_digest,
                target: None,
            },
        ))
        .id();
    commands.trigger(Connect { entity: client });
    Ok(())
}

fn report_disconnect(client: On<Add<Disconnected>>, reasons: Query<&Disconnected>) {
    if let Ok(disconnected) = reasons.get(client.entity)
        && disconnected.reason != DisconnectedReason::Unknown
    {
        error!("lost the server: {}", disconnected.reason);
    }
}
