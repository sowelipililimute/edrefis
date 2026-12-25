use bevy::prelude::*;
use bevy_enhanced_input::prelude::*;
use lightyear::prelude::{
    Controlled,
    client::input::InputSystems,
    input::native::{ActionState, InputMarker},
};
use logic::input::{FrameInputs, Input};

pub struct GameInputPlugin;

impl Plugin for GameInputPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(EnhancedInputPlugin)
            .add_input_context_to::<FixedPreUpdate, LocalPlayer>()
            .add_observer(bind_controls)
            .add_systems(
                FixedPreUpdate,
                sample_inputs
                    .in_set(InputSystems::WriteClientInputs)
                    .after(EnhancedInputSystems::Apply),
            );
    }
}

#[derive(Component)]
pub struct LocalPlayer;

#[derive(InputAction)]
#[action_output(bool)]
struct Held;

#[derive(Component)]
struct BoundInput(Input);

fn default_bindings(input: Input) -> Vec<Binding> {
    let (key, button) = match input {
        Input::Up => (KeyCode::ArrowUp, Some(GamepadButton::DPadUp)),
        Input::Down => (KeyCode::ArrowDown, Some(GamepadButton::DPadDown)),
        Input::Left => (KeyCode::ArrowLeft, Some(GamepadButton::DPadLeft)),
        Input::Right => (KeyCode::ArrowRight, Some(GamepadButton::DPadRight)),
        Input::CW => (KeyCode::KeyX, Some(GamepadButton::East)),
        Input::CCW => (KeyCode::KeyZ, Some(GamepadButton::South)),
        Input::CW2 => (KeyCode::KeyV, Some(GamepadButton::North)),
        Input::CCW2 => (KeyCode::KeyC, Some(GamepadButton::West)),
        Input::DebugLevel => (KeyCode::KeyA, None),
        Input::Start => (KeyCode::Enter, Some(GamepadButton::Start)),
    };

    [Some(key.into()), button.map(Binding::from)]
        .into_iter()
        .flatten()
        .collect()
}

fn bind_controls(field: On<Add<Controlled>>, mut commands: Commands) {
    commands
        .entity(field.entity)
        .insert((
            LocalPlayer,
            InputMarker::<FrameInputs>::default(),
            ActionState::<FrameInputs>::default(),
        ))
        .with_related_entities::<ActionOf<LocalPlayer>>(|actions| {
            for input in Input::ALL {
                actions
                    .spawn((Action::<Held>::new(), BoundInput(input)))
                    .with_related_entities::<BindingOf>(|bindings| {
                        for binding in default_bindings(input) {
                            bindings.spawn(binding);
                        }
                    });
            }
        });
}

fn sample_inputs(
    mut fields: Query<(&mut ActionState<FrameInputs>, &Actions<LocalPlayer>)>,
    held: Query<(&BoundInput, &Action<Held>)>,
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
