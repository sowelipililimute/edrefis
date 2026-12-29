use bevy::{
    input_focus::{InputFocus, InputFocusVisible},
    math::CompassOctant,
    prelude::*,
    ui::auto_directional_navigation::{AutoDirectionalNavigation, AutoDirectionalNavigator},
};
use bevy_enhanced_input::prelude::*;
use logic::input::Input;

use crate::{
    input::{BoundInput, MenuActivate, MenuMove},
    scene::seats::Seat,
    ui::events::Activate,
};

pub fn plugin(app: &mut App) {
    app.add_observer(add_menu_actions)
        .add_observer(on_fire_menu_move)
        .add_observer(on_fire_menu_activate);
}

fn add_menu_actions(seat: On<Add<Seat>>, mut commands: Commands) {
    commands
        .entity(seat.entity)
        .with_related_entities::<ActionOf<Seat>>(|actions| {
            for it in [
                (Input::Down, CompassOctant::South),
                (Input::Left, CompassOctant::West),
                (Input::Right, CompassOctant::East),
                (Input::Up, CompassOctant::North),
            ] {
                actions.spawn((Action::<MenuMove>::new(), MenuMove(it.1), BoundInput(it.0)));
            }

            actions.spawn((Action::<MenuActivate>::new(), BoundInput(Input::Activate)));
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
    event: On<Complete<MenuActivate>>,
    input_focus: Res<InputFocus>,
    mut commands: Commands,
) {
    let Some(focused) = input_focus.get() else {
        return;
    };

    commands.trigger(Activate {
        triggered: focused,
        activator: Some(event.context),
    });
}
