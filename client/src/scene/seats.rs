use bevy::{
    input::{ButtonState, gamepad::GamepadButtonStateChangedEvent},
    prelude::*,
};
use bevy_enhanced_input::prelude::*;

#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct Seat {
    pub id: u8,
    pub device: SeatDevice,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SeatDevice {
    #[default]
    Any,
    Keyboard,
    Pad(Entity),
    Waiting,
}

impl SeatDevice {
    pub fn allows(self, binding: &Binding) -> bool {
        match binding {
            Binding::Keyboard { .. } => matches!(self, Self::Any | Self::Keyboard),
            Binding::GamepadButton { .. } => matches!(self, Self::Any | Self::Pad(_)),
            _ => false,
        }
    }

    pub fn gamepad(self) -> GamepadDevice {
        match self {
            Self::Any => GamepadDevice::Any,
            Self::Pad(pad) => GamepadDevice::Single(pad),
            Self::Keyboard | Self::Waiting => GamepadDevice::None,
        }
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, join_with_pad)
        .add_systems(Update, join_with_keyboard)
        .add_observer(on_pad_lost);
}

fn claim_or_spawn(
    seats: &mut Query<(Entity, &mut Seat)>,
    device: SeatDevice,
    commands: &mut Commands,
) -> Option<Entity> {
    if let Some((entity, _)) = seats.iter().find(|seat| seat.1.device == device) {
        return Some(entity);
    }

    if let Some((entity, mut held)) = seats
        .iter_mut()
        .filter(|seat| seat.1.device == SeatDevice::Waiting)
        .min_by_key(|held| held.1.id)
    {
        held.device = device;
        return Some(entity);
    }

    let id = (0..=u8::MAX).find(|id| seats.iter().all(|seat| seat.1.id != *id))?;
    Some(commands.spawn(Seat { id, device }).id())
}

fn join_with_pad(
    mut events: MessageReader<GamepadButtonStateChangedEvent>,
    mut seats: Query<(Entity, &mut Seat)>,
    mut commands: Commands,
) {
    for event in events.read() {
        if event.state != ButtonState::Pressed {
            continue;
        }

        claim_or_spawn(&mut seats, SeatDevice::Pad(event.entity), &mut commands);
    }
}

fn join_with_keyboard(
    keys: Res<ButtonInput<KeyCode>>,
    mut seats: Query<(Entity, &mut Seat)>,
    mut commands: Commands,
) {
    if keys.get_just_pressed().len() == 0 {
        return;
    }

    claim_or_spawn(&mut seats, SeatDevice::Keyboard, &mut commands);
}

fn on_pad_lost(pad: On<Remove<Gamepad>>, mut seats: Query<&mut Seat>) {
    for mut seat in &mut seats {
        if seat.device == SeatDevice::Pad(pad.entity) {
            seat.device = SeatDevice::Waiting;
        }
    }
}
