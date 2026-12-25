use bevy::prelude::*;
use logic::field::field_bundle;

use lightyear::prelude::{client::*, *};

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
    let client = commands
        .spawn((
            DespawnOnExit(NetworkState::Multiplayer),
            RawClient,
            #[cfg(target_family = "wasm")]
            LocalAddr(([0, 0, 0, 0], 0).into()),
            ReplicationReceiver,
            WebTransportClientIo {
                target: Some("https://edrefis.blackquill.cc:8088/".into()),
                certificate_digest: String::new(),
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
