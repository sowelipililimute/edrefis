use bevy::prelude::*;
use lightyear::prelude::{client::*, *};
use logic::{
    field::FieldSlot,
    profile::{Profile, ProfileChannel, StartSolo},
};

use crate::{scene::ui::button, state::NetworkState, ui::*};

#[derive(Component)]
struct LobbyMenu;

#[derive(Event, Clone, Debug)]
enum Action {
    StartSolo,
}

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        toggle_menu.run_if(in_state(NetworkState::Multiplayer)),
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
            column(),
            spacing(4.),
            padding(10.),
            children![(
                button(),
                text("start solo"),
                events::on_activate(Action::StartSolo)
            )],
        ));
    } else if !wanted {
        for menu in &menus {
            commands.entity(menu).despawn();
        }
    }
}

fn on_action(
    action: On<Action>,
    mut client: Single<&mut MessageSender<StartSolo>, With<RawClient>>,
) {
    match action.event() {
        Action::StartSolo => client.send::<ProfileChannel>(StartSolo),
    }
}
