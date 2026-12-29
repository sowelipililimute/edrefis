use bevy::{
    ecs::system::SystemParam,
    input_focus::{
        InputFocus, InputFocusVisible,
        directional_navigation::{FocusableArea, NavNeighbor},
        navigator::find_best_candidate,
    },
    math::CompassOctant,
    prelude::*,
    ui::{
        UiSystems,
        auto_directional_navigation::{AutoDirectionalNavigation, AutoDirectionalNavigator},
    },
};
use bevy_enhanced_input::prelude::*;
use logic::input::Input;

use crate::{
    input::{BoundInput, MenuActivate, MenuMove},
    scene::seats::Seat,
    ui::{Focused, events::Activate},
};

pub fn plugin(app: &mut App) {
    app.add_observer(add_menu_actions)
        .add_observer(on_fire_menu_move)
        .add_observer(on_fire_menu_activate)
        .add_observer(leave_shared_navigation)
        .add_systems(PostUpdate, focus_first_seat_node.after(UiSystems::Layout));
}

#[derive(Component)]
#[relationship(relationship_target = SeatNodes)]
#[require(Focused)]
pub struct SeatNode(pub Entity);

#[derive(Component)]
#[relationship_target(relationship = SeatNode)]
pub struct SeatNodes(Vec<Entity>);

#[derive(SystemParam)]
struct SeatNavigator<'w, 's> {
    seats: Query<'w, 's, &'static SeatNodes>,
    nodes: Query<
        'w,
        's,
        (
            Entity,
            &'static ComputedNode,
            &'static UiGlobalTransform,
            &'static InheritedVisibility,
        ),
    >,
    focused: Query<'w, 's, &'static Focused>,
}

impl SeatNavigator<'_, '_> {
    fn visible(&self, seat: Entity) -> Vec<FocusableArea> {
        let Ok(owned) = self.seats.get(seat) else {
            return Vec::new();
        };
        self.nodes
            .iter_many(owned.iter())
            .matched()
            .filter(|(_, node, _, vis)| vis.get() && !node.is_empty())
            .map(|(entity, node, transform, _)| FocusableArea {
                entity,
                position: transform.translation * node.inverse_scale_factor(),
                size: node.size() * node.inverse_scale_factor(),
            })
            .collect()
    }

    fn is_focused(&self, node: Entity) -> bool {
        self.focused.get(node).is_ok_and(|focused| focused.0)
    }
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

fn leave_shared_navigation(node: On<Insert<SeatNode>>, mut commands: Commands) {
    commands
        .entity(node.entity)
        .remove::<AutoDirectionalNavigation>();
}

fn focus_first_seat_node(
    seats: Query<(Entity, &SeatNodes)>,
    navigator: SeatNavigator,
    mut commands: Commands,
) {
    for (seat, owned) in &seats {
        let visible = navigator.visible(seat);
        if visible.iter().any(|area| navigator.is_focused(area.entity)) {
            continue;
        }
        let Some(first) = visible.iter().min_by_key(|area| {
            let corner = area.position - area.size / 2.0;
            (corner.y.round() as i32, corner.x.round() as i32)
        }) else {
            continue;
        };
        for hidden in owned.iter().filter(|node| navigator.is_focused(*node)) {
            commands.entity(hidden).insert(Focused(false));
        }
        commands.entity(first.entity).insert(Focused(true));
    }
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
    seat_navigator: SeatNavigator,
    mut commands: Commands,
) -> Result {
    let act = q_menu_move.get(event.action)?;

    let own = seat_navigator.visible(event.context);
    if !own.is_empty() {
        if let Some(from) = own
            .iter()
            .find(|area| seat_navigator.is_focused(area.entity))
        {
            let map = &auto_directional_navigator.manual_directional_navigation.map;
            let to = match map.get_neighbor(from.entity, act.0) {
                NavNeighbor::Blocked => None,
                NavNeighbor::Set(to) if own.iter().any(|area| area.entity == to) => Some(to),
                _ => find_best_candidate(from, act.0, &own, &auto_directional_navigator.config),
            };
            if let Some(to) = to {
                commands.entity(from.entity).insert(Focused(false));
                commands.entity(to).insert(Focused(true));
            }
        }
        return Ok(());
    }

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
    seat_navigator: SeatNavigator,
    mut commands: Commands,
) {
    let own = seat_navigator.visible(event.context);
    let focused = if own.is_empty() {
        input_focus.get()
    } else {
        own.iter()
            .map(|area| area.entity)
            .find(|node| seat_navigator.is_focused(*node))
    };
    let Some(focused) = focused else {
        return;
    };

    commands.trigger(Activate {
        triggered: focused,
        activator: Some(event.context),
    });
}
