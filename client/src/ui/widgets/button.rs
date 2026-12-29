use bevy::{
    prelude::*,
    ui::{InteractionDisabled, Pressed},
    ui_widgets::{ActivateOnPress, Button},
};

use crate::{scene::directional_navigation::SeatNode, ui::events::Activate};

pub fn plugin(app: &mut App) {
    app.add_observer(button_on_pointer_click)
        .add_observer(button_on_pointer_down)
        .add_observer(button_on_pointer_up)
        .add_observer(button_on_pointer_drag_end)
        .add_observer(button_on_pointer_cancel);
}

fn button_on_pointer_click(
    mut click: On<PointerClick>,
    mut q_state: Query<
        (
            Has<Pressed>,
            Has<InteractionDisabled>,
            Has<ActivateOnPress>,
            Option<&SeatNode>,
        ),
        With<Button>,
    >,
    mut commands: Commands,
) {
    if let Ok((pressed, disabled, activate_on_press, seat)) = q_state.get_mut(click.entity) {
        click.propagate(false);
        if pressed && !disabled && !activate_on_press {
            commands.trigger(Activate {
                triggered: click.entity,
                activator: seat.map(|seat| seat.0),
            });
        }
    }
}

fn button_on_pointer_down(
    mut press: On<PointerPress>,
    mut q_state: Query<
        (
            Entity,
            Has<InteractionDisabled>,
            Has<Pressed>,
            Has<ActivateOnPress>,
            Option<&SeatNode>,
        ),
        With<Button>,
    >,
    mut commands: Commands,
) {
    if let Ok((button, disabled, pressed, activate_on_press, seat)) = q_state.get_mut(press.entity)
    {
        press.propagate(false);
        if !disabled && !pressed {
            commands.entity(button).insert(Pressed);
            if activate_on_press {
                commands.trigger(Activate {
                    triggered: button,
                    activator: seat.map(|seat| seat.0),
                });
            }
        }
    }
}

fn button_on_pointer_up(
    mut release: On<PointerRelease>,
    mut q_state: Query<(Entity, Has<InteractionDisabled>, Has<Pressed>), With<Button>>,
    mut commands: Commands,
) {
    if let Ok((button, disabled, pressed)) = q_state.get_mut(release.entity) {
        release.propagate(false);
        if !disabled && pressed {
            commands.entity(button).remove::<Pressed>();
        }
    }
}

fn button_on_pointer_drag_end(
    mut drag_end: On<PointerDragEnd>,
    mut q_state: Query<(Entity, Has<InteractionDisabled>, Has<Pressed>), With<Button>>,
    mut commands: Commands,
) {
    if let Ok((button, disabled, pressed)) = q_state.get_mut(drag_end.entity) {
        drag_end.propagate(false);
        if !disabled && pressed {
            commands.entity(button).remove::<Pressed>();
        }
    }
}

fn button_on_pointer_cancel(
    mut cancel: On<PointerCancel>,
    mut q_state: Query<(Entity, Has<InteractionDisabled>, Has<Pressed>), With<Button>>,
    mut commands: Commands,
) {
    if let Ok((button, disabled, pressed)) = q_state.get_mut(cancel.entity) {
        cancel.propagate(false);
        if !disabled && pressed {
            commands.entity(button).remove::<Pressed>();
        }
    }
}
