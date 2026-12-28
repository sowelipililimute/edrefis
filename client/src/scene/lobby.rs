use bevy::{input_focus::AutoFocus, prelude::*};
use lightyear::prelude::{client::*, *};
use logic::{
    field::FieldSlot,
    profile::{Profile, ProfileChannel, SlotPlayer, StartDoubles, StartSolo},
};

use crate::{scene::ui::button, state::NetworkState, ui::*};

#[derive(Component)]
struct LobbyMenu;

#[derive(Component, Default)]
struct PlayerList(Vec<(String, Entity)>);

#[derive(Event, Clone, Debug)]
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
    me: Query<(), (With<Controlled>, With<Profile>)>,
    my_slot: Query<(), (With<Controlled>, With<FieldSlot>)>,
    menus: Query<Entity, With<LobbyMenu>>,
    mut commands: Commands,
) {
    let wanted = !me.is_empty() && my_slot.is_empty();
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

fn update_player_list(
    players: Query<(Entity, &Profile), Without<Controlled>>,
    slots: Query<&SlotPlayer>,
    mut lists: Query<(Entity, &mut PlayerList)>,
    mut commands: Commands,
) {
    let mut free: Vec<(String, Entity)> = players
        .iter()
        .filter(|(player, _)| !slots.iter().any(|slot| slot.0 == *player))
        .map(|(player, profile)| (profile.username.clone(), player))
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
    action: On<Action>,
    mut client: Single<
        (
            &mut MessageSender<StartSolo>,
            &mut MessageSender<StartDoubles>,
        ),
        With<RawClient>,
    >,
) {
    match action.event() {
        Action::StartSolo => client.0.send::<ProfileChannel>(StartSolo),
        Action::StartDoubles(entity) => client.1.send::<ProfileChannel>(StartDoubles(*entity)),
    }
}
