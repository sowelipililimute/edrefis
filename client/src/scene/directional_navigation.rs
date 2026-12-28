use bevy::{
    input_focus::{InputFocus, InputFocusVisible},
    math::CompassOctant,
    prelude::*,
    ui::{
        InteractionDisabled, Pressed,
        auto_directional_navigation::{AutoDirectionalNavigation, AutoDirectionalNavigator},
    },
    ui_widgets::{Activate, ActivateOnPress, Button},
};
use bevy_enhanced_input::prelude::*;
use logic::input::Input;

use crate::input::{AppInputs, BoundInput, KeyBindings, MenuActivate, MenuMove};

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, on_startup)
        .add_observer(on_fire_menu_move)
        .add_observer(on_fire_menu_activate)
        .add_observer(button_on_pointer_click)
        .add_observer(button_on_pointer_down)
        .add_observer(button_on_pointer_up)
        .add_observer(button_on_pointer_drag_end)
        .add_observer(button_on_pointer_cancel);
}

fn on_startup(mut commands: Commands, key_bindings: Res<KeyBindings>) {
    commands
        .spawn((AppInputs,))
        .with_related_entities::<ActionOf<AppInputs>>(|actions| {
            for it in [
                (Input::Down, CompassOctant::South),
                (Input::Left, CompassOctant::West),
                (Input::Right, CompassOctant::East),
                (Input::Up, CompassOctant::North),
            ] {
                actions
                    .spawn((Action::<MenuMove>::new(), MenuMove(it.1), BoundInput(it.0)))
                    .with_related_entities::<BindingOf>(|bindings| {
                        for binding in key_bindings.bindings(it.0) {
                            bindings.spawn(*binding);
                        }
                    });
            }

            actions
                .spawn((Action::<MenuActivate>::new(), BoundInput(Input::Activate)))
                .with_related_entities::<BindingOf>(|bindings| {
                    for binding in key_bindings.bindings(Input::Activate) {
                        bindings.spawn(*binding);
                    }
                });
        });
}

type NavNodes<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static ComputedNode,
        &'static UiGlobalTransform,
        &'static InheritedVisibility,
    ),
    With<AutoDirectionalNavigation>,
>;

fn top_left_most(nodes: &NavNodes) -> Option<Entity> {
    nodes
        .iter()
        .filter(|(_, node, _, vis)| vis.get() && !node.is_empty())
        .min_by_key(|(_, node, transform, _)| {
            let corner = transform.translation - node.size() / 2.0;
            (corner.y.round() as i32, corner.x.round() as i32)
        })
        .map(|(entity, ..)| entity)
}

fn on_fire_menu_move(
    event: On<Complete<MenuMove>>,
    q_menu_move: Query<&MenuMove>,
    mut auto_directional_navigator: AutoDirectionalNavigator,
    mut focus_visible: ResMut<InputFocusVisible>,
    nodes: NavNodes,
) -> Result {
    let act = q_menu_move.get(event.action)?;
    focus_visible.0 = true;

    let focus = &mut auto_directional_navigator
        .manual_directional_navigation
        .focus;

    let has_focus = focus
        .get()
        .and_then(|e| nodes.get(e).ok())
        .is_some_and(|(_, _, _, vis)| vis.get());

    if !has_focus {
        if let Some(entity) = top_left_most(&nodes) {
            focus.set(entity, bevy::input_focus::FocusCause::Navigated);
        }
        return Ok(());
    }

    _ = auto_directional_navigator.navigate(act.0);

    Ok(())
}

fn on_fire_menu_activate(
    _event: On<Complete<MenuActivate>>,
    input_focus: Res<InputFocus>,
    mut commands: Commands,
) {
    let Some(focused) = input_focus.get() else {
        return;
    };

    commands.trigger(Activate { entity: focused });
}

fn button_on_pointer_click(
    mut click: On<PointerClick>,
    mut q_state: Query<
        (Has<Pressed>, Has<InteractionDisabled>, Has<ActivateOnPress>),
        With<Button>,
    >,
    mut commands: Commands,
) {
    if let Ok((pressed, disabled, activate_on_press)) = q_state.get_mut(click.entity) {
        click.propagate(false);
        if pressed && !disabled && !activate_on_press {
            commands.trigger(Activate {
                entity: click.entity,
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
        ),
        With<Button>,
    >,
    mut commands: Commands,
) {
    if let Ok((button, disabled, pressed, activate_on_press)) = q_state.get_mut(press.entity) {
        press.propagate(false);
        if !disabled && !pressed {
            commands.entity(button).insert(Pressed);
            if activate_on_press {
                commands.trigger(Activate { entity: button });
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
