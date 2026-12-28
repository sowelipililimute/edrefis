use crate::{
    input::{AppInputs, BoundInput, KeyBindings, Pause},
    scene::ui::button,
    ui::*,
};
use bevy::{input_focus::AutoFocus, prelude::*};
use bevy_enhanced_input::prelude::*;
use lightyear::prelude::*;
use logic::{
    field::FieldSlot,
    input::Input,
    profile::{EndGame, Profile, ProfileChannel},
};

use crate::{
    state::{ClientState, PauseState},
    ui::colors,
};

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, on_startup)
        .add_systems(OnEnter(PauseState::Paused), on_pause)
        .add_observer(action)
        .add_observer(on_fire_pause)
        .add_observer(on_game_ended);
}

#[derive(Event, Clone, Debug)]
pub enum Message {
    Resume,
    Exit,
    EndGame,
}

pub fn action(
    on: On<Message>,
    mut pause_state: ResMut<NextState<PauseState>>,
    mut game_state: ResMut<NextState<ClientState>>,
    client: Option<Single<&mut MessageSender<EndGame>>>,
) {
    match (on.event(), client) {
        (Message::Resume, _) => pause_state.set(PauseState::Running),
        (Message::Exit, _) => game_state.set(ClientState::Title),
        (Message::EndGame, Some(mut sender)) => {
            sender.send::<ProfileChannel>(EndGame);
        }
        (Message::EndGame, None) => {}
    }
}

fn on_startup(mut commands: Commands, key_bindings: Res<KeyBindings>) {
    commands
        .spawn((AppInputs,))
        .with_related_entities::<ActionOf<AppInputs>>(|actions| {
            actions
                .spawn((Action::<Pause>::new(), BoundInput(Input::Start)))
                .with_related_entities::<BindingOf>(|bindings| {
                    for binding in key_bindings.bindings(Input::Start) {
                        bindings.spawn(*binding);
                    }
                });
        });
}

fn on_fire_pause(_pause: On<Complete<Pause>>, mut pause_state: ResMut<NextState<PauseState>>) {
    pause_state.set_if_different(PauseState::Paused);
}

fn on_pause(
    mut commands: Commands,
    me: Query<(), (With<Controlled>, With<Profile>)>,
    my_slot: Query<(), (With<Controlled>, With<FieldSlot>)>,
) {
    let is_ongoing_multiplayer = !me.is_empty() && !my_slot.is_empty();

    commands
        .spawn((
            DespawnOnExit(PauseState::Paused),
            column(),
            spacing(4.),
            padding(10.),
            style(|node| {
                node.width = Val::Vw(100.);
                node.height = Val::Vh(100.);
            }),
            background::color(colors::BLACK.with_alpha(0.4)),
        ))
        .with_children(|parent| {
            parent.spawn((text("menu"), font::color(colors::WHITE)));
            parent.spawn((
                button(),
                text("resume"),
                events::on_activate(Message::Resume),
                AutoFocus,
            ));
            if is_ongoing_multiplayer {
                parent.spawn((
                    button(),
                    text("end game"),
                    events::on_activate(Message::EndGame),
                ));
            }
            parent.spawn((button(), text("exit"), events::on_activate(Message::Exit)));
        });
}

fn on_game_ended(
    slot: On<Remove<FieldSlot>>,
    mine: Query<(), With<Controlled>>,
    pause_state: Option<ResMut<NextState<PauseState>>>,
) {
    if mine.contains(slot.entity)
        && let Some(mut pause_state) = pause_state
    {
        pause_state.set_if_different(PauseState::Running);
    }
}
