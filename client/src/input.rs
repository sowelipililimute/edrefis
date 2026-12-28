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

use crate::state::PauseState;

pub struct GameInputPlugin;

impl Plugin for GameInputPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(EnhancedInputPlugin)
            .add_input_context_to::<FixedPreUpdate, LocalPlayer>()
            .add_input_context::<AppInputs>()
            .add_observer(bind_controls)
            .add_systems(
                Update,
                on_controls_changed.run_if(resource_changed::<KeyBindings>),
            )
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
pub struct AppInputs;

#[derive(Component)]
pub struct LocalPlayer;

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

fn bind_controls(
    slot: On<Add<(Controlled, FieldSlot)>>,
    slots: Query<(), (With<Controlled>, With<FieldSlot>, Without<LocalPlayer>)>,
    mut commands: Commands,
    key_bindings: Res<KeyBindings>,
) {
    if !slots.contains(slot.entity) {
        return;
    }

    commands
        .entity(slot.entity)
        .insert((
            LocalPlayer,
            InputMarker::<FrameInputs>::default(),
            ActionState::<FrameInputs>::default(),
        ))
        .with_related_entities::<ActionOf<LocalPlayer>>(|actions| {
            for input in Input::ALL {
                actions
                    .spawn((Action::<NetInput>::new(), BoundInput(input)))
                    .with_related_entities::<BindingOf>(|bindings| {
                        for binding in key_bindings.bindings(input) {
                            bindings.spawn(*binding);
                        }
                    });
            }
        });
}

fn on_controls_changed(
    q_actions: Query<(Entity, &BoundInput, &Bindings)>,
    mut commands: Commands,
    key_bindings: Res<KeyBindings>,
) {
    for (entity, action, bindings) in &q_actions {
        for binding in bindings {
            commands.entity(binding).despawn();
        }
        let mut cmds = commands.entity(entity);
        cmds.with_related_entities::<BindingOf>(|bindings| {
            for binding in key_bindings.bindings(action.0) {
                bindings.spawn(*binding);
            }
        });
    }
}

fn pause_inputs(players: Query<Entity, With<LocalPlayer>>, mut commands: Commands) {
    for player in players {
        commands
            .entity(player)
            .insert(ContextActivity::<LocalPlayer>::INACTIVE);
    }
}

fn unpause_inputs(players: Query<Entity, With<LocalPlayer>>, mut commands: Commands) {
    for player in players {
        commands
            .entity(player)
            .insert(ContextActivity::<LocalPlayer>::ACTIVE);
    }
}

fn sample_net_inputs(
    mut fields: Query<(&mut ActionState<FrameInputs>, &Actions<LocalPlayer>)>,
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
