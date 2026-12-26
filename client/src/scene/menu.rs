use crate::{
    input::{AppInputs, BoundInput, KeyBindings, Pause},
    scene::ui::button,
    ui::*,
};
use bevy::prelude::*;
use bevy_enhanced_input::prelude::*;
use logic::input::Input;

use crate::{
    state::{ClientState, PauseState},
    ui::colors,
};

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, on_startup)
        .add_systems(OnEnter(PauseState::Paused), on_pause)
        .add_observer(action)
        .add_observer(on_fire_pause);
}

#[derive(Event, Clone, Debug)]
pub enum Message {
    Resume,
    Exit,
}

pub fn action(
    on: On<Message>,
    mut pause_state: ResMut<NextState<PauseState>>,
    mut game_state: ResMut<NextState<ClientState>>,
) {
    match on.event() {
        Message::Resume => pause_state.set(PauseState::Running),
        Message::Exit => game_state.set(ClientState::Title),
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

fn on_pause(mut commands: Commands) {
    commands.spawn((
        DespawnOnExit(PauseState::Paused),
        column(),
        spacing(4.),
        padding(10.),
        style(|node| {
            node.width = Val::Vw(100.);
            node.height = Val::Vh(100.);
        }),
        background::color(colors::BLACK.with_alpha(0.4)),
        children![
            (text("menu"), font::color(colors::WHITE)),
            (
                button(),
                text("resume"),
                events::on_activate(Message::Resume)
            ),
            (button(), text("exit"), events::on_activate(Message::Exit)),
        ],
    ));
}
