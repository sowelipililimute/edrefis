use bevy::{
    prelude::*,
    settings::{ReflectSettingsGroup, SaveSettingsSync, SettingsGroup},
};
use logic::{
    field::{FieldSlot, FieldSlotOf, field_bundle, field_slot_bundle},
    profile::{Join, Profile, ProfileChannel, SlotPlayer},
};

use bevy_enhanced_input::prelude::*;
use lightyear::prelude::{client::*, *};

use crate::{
    input::{MenuActivate, PlayerSeat, SeatPlayer},
    scene::{seats::Seat, ui::header},
    state::NetworkState,
};

const HOST: &str = "edrefis.blackquill.cc:8088";
const WS_HOST: &str = "edrefis.blackquill.cc";

#[derive(Component)]
struct PendingWebTransport(Timer);

#[derive(SettingsGroup, Reflect, Resource, Default)]
#[reflect(Resource, SettingsGroup, Default)]
#[settings_group(group = "profile")]
pub struct ProfileSettings {
    pub username: String,
}

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(NetworkState::Singleplayer), on_singleplayer)
        .add_systems(OnEnter(NetworkState::Multiplayer), on_multiplayer)
        .add_systems(
            Update,
            (check_fallback, link_online_slots).run_if(in_state(NetworkState::Multiplayer)),
        )
        .add_observer(on_connected)
        .add_observer(on_disconnect)
        .add_observer(on_start_singleplayer.run_if(in_state(NetworkState::Singleplayer)))
        .add_observer(on_local_seat_added);
}

#[derive(Component)]
struct StartPrompt;

fn on_singleplayer(mut commands: Commands) {
    commands.spawn((
        StartPrompt,
        DespawnOnExit(NetworkState::Singleplayer),
        Node {
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        children![header("press activate to start")],
    ));
}

fn on_start_singleplayer(
    activate: On<Complete<MenuActivate>>,
    prompt: Option<Single<Entity, With<StartPrompt>>>,
    mut commands: Commands,
    q_seat_player: Query<Has<SeatPlayer>>,
) {
    if let Some(prompt) = prompt {
        commands.entity(*prompt).despawn();
    };

    if q_seat_player.get(activate.context) == Ok(true) {
        return;
    }

    commands
        .spawn((
            field_bundle(10, 21, 1, 41, 30),
            DespawnOnExit(NetworkState::Singleplayer),
            Predicted,
        ))
        .with_related::<FieldSlotOf>((
            field_slot_bundle(4, 3),
            Controlled,
            PlayerSeat(activate.context),
        ));
}

fn on_multiplayer(mut commands: Commands) {
    commands.queue(SaveSettingsSync::IfChanged);
    #[cfg(target_family = "wasm")]
    if let Some(window) = web_sys::window() {
        let host = window.location().host().unwrap_or_default();
        if host.ends_with(".discordsays.com") {
            info!("Connecting to wss://{host}/ws");
            connect_socket(&mut commands, format!("wss://{host}/ws"));
            return;
        }
        if !js_sys::Reflect::get(&window, &"WebTransport".into())
            .is_ok_and(|value| value.is_function())
        {
            info!("Connecting to wss://{WS_HOST}/ws");
            connect_socket(&mut commands, format!("wss://{WS_HOST}/ws"));
            return;
        }
    }
    #[cfg(not(target_family = "wasm"))]
    if let Ok(server) = std::env::var("EDREFIS_SERVER") {
        connect_dev_server(&mut commands, &server);
        return;
    }
    info!("Connecting to WT https://{HOST}/");
    connect(
        &mut commands,
        "Connecting (WT)...",
        (
            WebTransportClientIo {
                target: Some(format!("https://{HOST}/")),
                certificate_digest: String::new(),
            },
            PendingWebTransport(Timer::from_seconds(5.0, TimerMode::Once)),
        ),
    );
}

#[cfg(not(target_family = "wasm"))]
fn connect_dev_server(commands: &mut Commands, server: &str) {
    use logic::protocol::DEV_CERT_DIGEST_PATH;

    let certificate_digest = std::env::var("EDREFIS_CERT_DIGEST")
        .or_else(|_| std::fs::read_to_string(DEV_CERT_DIGEST_PATH))
        .unwrap_or_else(|error| {
            error!("cannot read {DEV_CERT_DIGEST_PATH} {error}");
            String::new()
        });
    info!("Connecting to WT https://{server}/");
    connect(
        commands,
        "Connecting (WT)...",
        WebTransportClientIo {
            target: Some(format!("https://{server}/")),
            certificate_digest: certificate_digest.trim().to_owned(),
        },
    );
}

fn connect_socket(commands: &mut Commands, url: String) {
    #[cfg(not(target_family = "wasm"))]
    let _ = lightyear::websocket::prelude::rustls::crypto::aws_lc_rs::default_provider()
        .install_default();
    info!("Connecting to WS {url}");
    connect(
        commands,
        "Connecting (WS)...",
        WebSocketClientIo::from_url(default(), url),
    );
}

fn connect(commands: &mut Commands, status: &str, transport: impl Bundle) {
    let client = commands
        .spawn((
            DespawnOnExit(NetworkState::Multiplayer),
            Text::new(status),
            TextShadow {
                offset: Vec2::splat(1.),
                color: Color::BLACK,
            },
            Node {
                position_type: PositionType::Absolute,
                top: px(12),
                left: px(12),
                max_width: percent(90),
                ..default()
            },
            RawClient,
            LocalAddr(([0, 0, 0, 0], 0).into()),
            ReplicationReceiver,
            transport,
        ))
        .id();
    commands.trigger(Connect { entity: client });
}

fn check_fallback(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut pending: Query<(
        Entity,
        &mut PendingWebTransport,
        Has<Connected>,
        Has<Unlinked>,
    )>,
) {
    for (entity, mut timeout, connected, failed) in &mut pending {
        if connected {
            commands.entity(entity).remove::<PendingWebTransport>();
        } else if failed || timeout.0.tick(time.delta()).is_finished() {
            warn!("WebTransport connection failed or timed out, trying WebSocket");
            commands.entity(entity).despawn();
            connect_socket(&mut commands, format!("wss://{WS_HOST}/ws"));
        }
    }
}

fn link_online_slots(
    slots: Query<(Entity, &SlotPlayer), (With<Controlled>, With<FieldSlot>, Without<PlayerSeat>)>,
    players: Query<&Profile>,
    seats: Query<(Entity, &Seat)>,
    mut commands: Commands,
) {
    for (slot, player) in &slots {
        let Ok(id) = players.get(player.0) else {
            continue;
        };
        if let Some((seat, _)) = seats.iter().find(|(_, seat)| seat.id == id.seat) {
            commands.entity(slot).insert(PlayerSeat(seat));
        }
    }
}

fn on_connected(
    client: On<Add<Connected>>,
    mut clients: Query<(&mut Visibility, &mut MessageSender<Join>), With<RawClient>>,
    profile: Res<ProfileSettings>,
    seats: Query<&Seat>,
) {
    if let Ok((mut visibility, mut sender)) = clients.get_mut(client.entity) {
        *visibility = Visibility::Hidden;
        for seat in &seats {
            sender.send::<ProfileChannel>(Join {
                seat: seat.id,
                username: profile.username.clone(),
            });
        }
    }
}

fn on_local_seat_added(
    added: On<Add<Seat>>,
    seats: Query<&Seat>,
    mut clients: Query<&mut MessageSender<Join>, (With<RawClient>, With<Connected>)>,
    profile: Res<ProfileSettings>,
) {
    let Ok(seat) = seats.get(added.entity) else {
        return;
    };
    for mut sender in &mut clients {
        sender.send::<ProfileChannel>(Join {
            seat: seat.id,
            username: profile.username.clone(),
        });
    }
}

fn on_disconnect(
    client: On<Insert<Unlinked>>,
    mut clients: Query<
        (&Unlinked, &mut Text, &mut Visibility),
        (With<RawClient>, Without<PendingWebTransport>),
    >,
) {
    if let Ok((unlinked, mut label, mut visibility)) = clients.get_mut(client.entity) {
        error!("server connection failed: {:?}", unlinked.reason);
        label.0 = if *visibility == Visibility::Hidden {
            format!("Lost connection: {:?}", unlinked.reason)
        } else {
            format!("Could not connect: {:?}", unlinked.reason)
        };
        *visibility = Visibility::Inherited;
    }
}
