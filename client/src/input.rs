use std::collections::HashMap;

use bevy::{
    math::CompassOctant,
    prelude::*,
    settings::{ReflectSettingsGroup, SettingsGroup},
};
use bevy_enhanced_input::prelude::*;
use lightyear::prelude::{
    Controlled,
    client::input::InputSystems,
    input::native::{ActionState, InputMarker},
};
use logic::{
    field::FieldSlot,
    input::{FrameInputs, Input},
};

use crate::{
    scene::seats::{Seat, SeatDevice},
    state::PauseState,
};

pub struct GameInputPlugin;

impl Plugin for GameInputPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(EnhancedInputPlugin)
            .add_input_context_to::<FixedPreUpdate, LocallyControlledSlot>()
            .add_input_context::<Seat>()
            .add_observer(spawn_controls)
            .add_systems(Update, refresh_player_bindings)
            .add_systems(Update, refresh_seat_bindings)
            .add_systems(
                FixedPreUpdate,
                sample_net_inputs
                    .in_set(InputSystems::WriteClientInputs)
                    .after(EnhancedInputSystems::Apply),
            )
            .add_systems(OnEnter(PauseState::Paused), pause_inputs)
            .add_systems(OnExit(PauseState::Paused), unpause_inputs);
    }
}

#[derive(Component)]
pub struct LocallyControlledSlot;

#[derive(Component)]
#[relationship(relationship_target = SeatPlayer)]
pub struct PlayerSeat(pub Entity);

#[derive(Component)]
#[relationship_target(relationship = PlayerSeat)]
pub struct SeatPlayer(Entity);

#[derive(InputAction)]
#[action_output(bool)]
struct NetInput;

#[derive(InputAction)]
#[action_output(bool)]
pub struct Pause;

#[derive(InputAction, Component)]
#[action_output(bool)]
pub struct MenuMove(pub CompassOctant);

#[derive(InputAction)]
#[action_output(bool)]
pub struct MenuActivate;

#[derive(Component)]
pub struct BoundInput(pub Input);

#[derive(SettingsGroup, Reflect, Resource, Default)]
#[reflect(Resource, SettingsGroup, Default)]
#[settings_group(group = "key_bindings")]
pub struct KeyBindings {
    inputs: HashMap<Input, Vec<Binding>>,
}

const fn key(code: KeyCode) -> Binding {
    Binding::Keyboard {
        key: code,
        mod_keys: ModKeys::empty(),
    }
}

const fn pad(btn: GamepadButton) -> Binding {
    Binding::GamepadButton(btn)
}

impl KeyBindings {
    pub fn default_bindings_arrows(input: Input) -> &'static [Binding] {
        match input {
            Input::Up => const { &[key(KeyCode::ArrowUp), pad(GamepadButton::DPadUp)] },
            Input::Down => const { &[key(KeyCode::ArrowDown), pad(GamepadButton::DPadDown)] },
            Input::Left => const { &[key(KeyCode::ArrowLeft), pad(GamepadButton::DPadLeft)] },
            Input::Right => const { &[key(KeyCode::ArrowRight), pad(GamepadButton::DPadRight)] },
            Input::CW => const { &[key(KeyCode::KeyX), pad(GamepadButton::East)] },
            Input::CCW => const { &[key(KeyCode::KeyZ), pad(GamepadButton::South)] },
            Input::CW2 => const { &[key(KeyCode::KeyV), pad(GamepadButton::North)] },
            Input::CCW2 => const { &[key(KeyCode::KeyC), pad(GamepadButton::West)] },
            Input::DebugLevel => const { &[key(KeyCode::KeyA)] },
            Input::Start => const { &[key(KeyCode::Enter), pad(GamepadButton::Start)] },
            Input::Activate => const { &[key(KeyCode::Space), pad(GamepadButton::South)] },
        }
    }
    pub fn default_bindings_wasd(input: Input) -> &'static [Binding] {
        match input {
            Input::Up => const { &[key(KeyCode::KeyW), pad(GamepadButton::DPadUp)] },
            Input::Down => const { &[key(KeyCode::KeyS), pad(GamepadButton::DPadDown)] },
            Input::Left => const { &[key(KeyCode::KeyA), pad(GamepadButton::DPadLeft)] },
            Input::Right => const { &[key(KeyCode::KeyD), pad(GamepadButton::DPadRight)] },
            Input::CW => const { &[key(KeyCode::KeyJ), pad(GamepadButton::East)] },
            Input::CCW => const { &[key(KeyCode::KeyK), pad(GamepadButton::South)] },
            Input::CW2 => const { &[key(KeyCode::KeyL), pad(GamepadButton::North)] },
            Input::CCW2 => const { &[key(KeyCode::Semicolon), pad(GamepadButton::West)] },
            Input::DebugLevel => const { &[key(KeyCode::KeyQ)] },
            Input::Start => const { &[key(KeyCode::Enter), pad(GamepadButton::Start)] },
            Input::Activate => const { &[key(KeyCode::Space), pad(GamepadButton::South)] },
        }
    }
    pub fn bindings(&self, input: Input) -> &[Binding] {
        if let Some(bindings) = self.inputs.get(&input) {
            bindings
        } else {
            Self::default_bindings_arrows(input)
        }
    }
    pub fn set_binding(&mut self, input: Input, binding: Vec<Binding>) {
        self.inputs.insert(input, binding);
    }
    pub fn reset_to(&mut self, bindings: fn(Input) -> &'static [Binding]) {
        for input in Input::ALL {
            self.inputs.insert(input, bindings(input).into());
        }
    }
}

fn spawn_controls(
    slot: On<Add<(Controlled, FieldSlot)>>,
    slots: Query<
        (),
        (
            With<Controlled>,
            With<FieldSlot>,
            Without<LocallyControlledSlot>,
        ),
    >,
    mut commands: Commands,
) {
    if !slots.contains(slot.entity) {
        return;
    }

    commands
        .entity(slot.entity)
        .insert((
            LocallyControlledSlot,
            InputMarker::<FrameInputs>::default(),
            ActionState::<FrameInputs>::default(),
        ))
        .with_related_entities::<ActionOf<LocallyControlledSlot>>(|actions| {
            for input in Input::ALL {
                actions.spawn((
                    Action::<NetInput>::new(),
                    BoundInput(input),
                    ActionSettings {
                        require_reset: true,
                        ..default()
                    },
                ));
            }
        });
}

fn rebuild_bindings<'a>(
    commands: &mut Commands,
    actions: impl Iterator<Item = (Entity, &'a BoundInput)>,
    device: SeatDevice,
    key_bindings: &KeyBindings,
) {
    for (action, input) in actions {
        commands
            .entity(action)
            .despawn_related::<Bindings>()
            .with_related_entities::<BindingOf>(|bindings| {
                for binding in key_bindings.bindings(input.0) {
                    if device.allows(binding) {
                        bindings.spawn(*binding);
                    }
                }
            });
    }
}

fn refresh_seat_bindings(
    seats: Query<(Entity, Ref<Seat>, &Actions<Seat>)>,
    actions: Query<(Entity, &BoundInput)>,
    key_bindings: Res<KeyBindings>,
    mut commands: Commands,
) {
    for (entity, seat, seat_actions) in &seats {
        if !seat.is_changed() && !key_bindings.is_changed() {
            continue;
        }
        commands.entity(entity).insert(seat.device.gamepad());
        rebuild_bindings(
            &mut commands,
            actions.iter_many(seat_actions).flatten(),
            seat.device,
            &key_bindings,
        );
    }
}

fn refresh_player_bindings(
    players: Query<(Entity, Option<&PlayerSeat>, &Actions<LocallyControlledSlot>)>,
    changed_players: Query<(), Or<(Added<LocallyControlledSlot>, Changed<PlayerSeat>)>>,
    seats: Query<Ref<Seat>>,
    actions: Query<(Entity, &BoundInput)>,
    key_bindings: Res<KeyBindings>,
    mut commands: Commands,
) {
    for (player, player_seat, player_actions) in &players {
        let seat = player_seat.and_then(|seat| seats.get(seat.0).ok());
        let changed = key_bindings.is_changed()
            || changed_players.contains(player)
            || seat.as_ref().is_some_and(|seat| seat.is_changed());
        let Some(seat) = seat.as_ref() else {
            continue;
        };
        if !changed {
            continue;
        }

        commands.entity(player).insert(seat.device.gamepad());

        rebuild_bindings(
            &mut commands,
            actions.iter_many(player_actions).flatten(),
            seat.device,
            &key_bindings,
        );
    }
}

fn pause_inputs(players: Query<Entity, With<LocallyControlledSlot>>, mut commands: Commands) {
    for player in players {
        commands
            .entity(player)
            .insert(ContextActivity::<LocallyControlledSlot>::INACTIVE);
    }
}

fn unpause_inputs(players: Query<Entity, With<LocallyControlledSlot>>, mut commands: Commands) {
    for player in players {
        commands
            .entity(player)
            .insert(ContextActivity::<LocallyControlledSlot>::ACTIVE);
    }
}

fn sample_net_inputs(
    mut fields: Query<(
        &mut ActionState<FrameInputs>,
        &Actions<LocallyControlledSlot>,
    )>,
    held: Query<(&BoundInput, &Action<NetInput>)>,
) {
    for (mut state, actions) in &mut fields {
        state.0 = held
            .iter_many(actions)
            .flatten()
            .filter(|(_, held)| ***held)
            .fold(FrameInputs::default(), |frame, (bound, _)| {
                frame.with(bound.0)
            });
    }
}
