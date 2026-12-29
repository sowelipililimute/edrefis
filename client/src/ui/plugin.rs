use bevy::{
    input_focus::{FocusGained, FocusLost, InputFocusVisible, IsFocused, IsFocusedHelper},
    picking::hover::Hovered,
    prelude::*,
    ui::Pressed,
};

use crate::{
    scene::directional_navigation::SeatNode,
    ui::{Focused, transients::Focus, widgets},
};

use super::transients::{Base, Hover, Press, Transient, TransientlyStylable};

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (
            styles::<BorderColor>,
            styles::<BackgroundColor>,
            styles::<TextColor>,
            styles::<BoxShadow>,
            styles::<Outline>,
            styles::<BackgroundGradient>,
            sync_focus_visible.run_if(resource_changed::<InputFocusVisible>),
        ),
    )
    .add_observer(on_focus_event::<FocusGained>)
    .add_observer(on_focus_event::<FocusLost>)
    .add_plugins(widgets::button::plugin)
    .add_plugins(widgets::cover::plugin);
}

fn on_focus_event<T: EntityEvent>(
    event: On<T>,
    q_focused: Query<Has<Focused>, Without<SeatNode>>,
    is_focused: IsFocusedHelper,
    mut commands: Commands,
) {
    if !matches!(q_focused.get(event.event_target()), Ok(true)) {
        return;
    }

    if is_focused.is_focus_visible(event.event_target()) {
        commands.entity(event.event_target()).insert(Focused(true));
    } else {
        commands.entity(event.event_target()).insert(Focused(false));
    }
}

fn styles<T: TransientlyStylable>(
    q_styles: Query<(
        Entity,
        &Base<T>,
        Option<(&Transient<Hover, T>, &Hovered)>,
        Option<(&Transient<Focus, T>, &Focused)>,
        Option<(&Transient<Press, T>, &Pressed)>,
    )>,
    mut commands: Commands,

    q_changed: Query<Entity, Or<(Changed<Hovered>, Changed<Focused>, Added<Pressed>)>>,
    mut released: RemovedComponents<Pressed>,
) {
    let entities = q_changed.iter().chain(released.read());

    for (entity, base, hovered, focused, pressed) in q_styles.iter_many(entities).matched() {
        let mut new = &base.0;

        if let Some((style, focused)) = focused
            && focused.0
        {
            new = &style.0
        };

        if let Some((style, hovered)) = hovered
            && hovered.0
        {
            new = &style.0;
        }

        if let Some((style, _)) = pressed {
            new = &style.0;
        }

        commands.entity(entity).try_insert(new.clone());
    }
}

fn sync_focus_visible(
    q_focused: Query<(Entity, &Focused), Without<SeatNode>>,
    is_focused: IsFocusedHelper,
    mut commands: Commands,
) {
    for (entity, focused) in &q_focused {
        let visible = is_focused.is_focus_visible(entity);
        if focused.0 != visible {
            commands.entity(entity).try_insert(Focused(visible));
        }
    }
}
