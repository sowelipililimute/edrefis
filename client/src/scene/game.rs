use bevy::prelude::*;
use logic::field::field_bundle;
use std::{
    env, fs,
    hash::{BuildHasher, RandomState},
    net::{Ipv4Addr, SocketAddr},
};

use lightyear::prelude::{client::*, *};
use logic::protocol::{DEFAULT_ADDRESS, DEV_CERT_DIGEST_PATH, DEV_PRIVATE_KEY, PROTOCOL_ID};

use crate::state::NetworkState;

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(NetworkState::Singleplayer), on_singleplayer)
        .add_systems(OnEnter(NetworkState::Multiplayer), on_multiplayer)
        .add_observer(on_disconnect);
}

fn on_singleplayer(mut commands: Commands) {
    commands.spawn((
        field_bundle(4),
        Controlled,
        DespawnOnExit(NetworkState::Singleplayer),
    ));
}

fn on_multiplayer(mut commands: Commands) -> Result {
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
            DespawnOnExit(NetworkState::Multiplayer),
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

fn on_disconnect(client: On<Add<Disconnected>>, reasons: Query<&Disconnected>) {
    if let Ok(disconnected) = reasons.get(client.entity)
        && disconnected.reason != DisconnectedReason::Unknown
    {
        error!("lost the server: {}", disconnected.reason);
    }
}
