use bevy::{input_focus::AutoFocus, prelude::*};
use lightyear::prelude::{client::*, *};
use logic::profile::{Profile, ProfileChannel, SlotPlayer, StartDoubles, StartSolo};

use crate::{
    scene::{seats::SeatLookuper, ui::button},
    state::NetworkState,
    ui::{events::Activated, *},
};

#[derive(Component)]
struct LobbyMenu;

#[derive(Component, Default)]
struct PlayerList(Vec<(String, Entity)>);

#[derive(Clone, Debug)]
enum Action {
    StartSolo,
    StartDoubles(Entity),
}

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (toggle_menu, update_player_list)
            .chain()
            .run_if(in_state(NetworkState::Multiplayer)),
    )
    .add_observer(on_action);
}

fn toggle_menu(
    mine: Query<Entity, (With<Controlled>, With<Profile>)>,
    slots: Query<&SlotPlayer>,
    menus: Query<Entity, With<LobbyMenu>>,
    mut commands: Commands,
) {
    let wanted = mine
        .iter()
        .any(|player| !slots.iter().any(|slot| slot.0 == player));
    if wanted && menus.is_empty() {
        commands.spawn((
            LobbyMenu,
            DespawnOnExit(NetworkState::Multiplayer),
            row(),
            spacing(4.),
            padding(10.),
            children![
                (
                    button(),
                    text("start solo"),
                    events::on_activate(Action::StartSolo),
                    AutoFocus,
                ),
                (text("start doubles with:"),),
                (PlayerList::default(), row(), spacing(4.)),
            ],
        ));
    } else if !wanted {
        for menu in &menus {
            commands.entity(menu).despawn();
        }
    }
}

fn seat_label(profile: &Profile) -> String {
    match profile.seat.0 {
        0 => profile.username.clone(),
        seat => format!("{} ({})", profile.username, seat + 1),
    }
}

fn update_player_list(
    players: Query<(Entity, &Profile, Has<Controlled>)>,
    slots: Query<&SlotPlayer>,
    mut lists: Query<(Entity, &mut PlayerList)>,
    mut commands: Commands,
) {
    let local_seats = players.iter().filter(|(_, _, local)| *local).count();

    let mut free: Vec<(String, Entity)> = players
        .iter()
        .filter(|(_, _, local)| !local || local_seats > 1)
        .filter(|(player, ..)| !slots.iter().any(|slot| slot.0 == *player))
        .map(|(player, profile, _)| (seat_label(profile), player))
        .collect();
    free.sort();

    for (entity, mut list) in &mut lists {
        if list.0 == free {
            continue;
        }
        commands
            .entity(entity)
            .despawn_children()
            .with_children(|parent| {
                for (username, player) in &free {
                    parent.spawn((
                        button(),
                        text(username.clone()),
                        events::on_activate(Action::StartDoubles(*player)),
                    ));
                }
            });
        list.0 = free.clone();
    }
}

fn on_action(
    action: On<Activated<Action>>,
    mut client: Single<
        (
            &mut MessageSender<StartSolo>,
            &mut MessageSender<StartDoubles>,
        ),
        With<RawClient>,
    >,
    lookuper: SeatLookuper,
) {
    let Some((me, _)) = lookuper.look_up_net(&action) else {
        return;
    };

    match action.event().message {
        Action::StartSolo => client.0.send::<ProfileChannel>(StartSolo { me }),
        Action::StartDoubles(opponent) => client
            .1
            .send::<ProfileChannel>(StartDoubles { me, opponent }),
    }
}
