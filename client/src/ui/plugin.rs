use bevy::{picking::hover::Hovered, prelude::*, ui::Pressed};

use super::transients::{Base, Hover, Press, Transient, TransientlyStylable};

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (
            styles::<BorderColor>,
            styles::<BackgroundColor>,
            styles::<TextColor>,
            styles::<BoxShadow>,
        ),
    );
}

fn styles<T: TransientlyStylable>(
    q_styles: Query<(
        Entity,
        &Base<T>,
        Option<(&Transient<Hover, T>, &Hovered)>,
        Option<(&Transient<Press, T>, &Pressed)>,
    )>,
    mut commands: Commands,

    q_changed: Query<Entity, Or<(Changed<Hovered>, Added<Pressed>)>>,
    mut released: RemovedComponents<Pressed>,
) {
    let entities = q_changed.iter().chain(released.read());

    for (entity, base, hovered, pressed) in q_styles.iter_many(entities).matched() {
        let mut new = &base.0;

        if let Some((style, hovered)) = hovered
            && hovered.0
        {
            new = &style.0;
        }

        if let Some((style, _)) = pressed {
            new = &style.0;
        }

        commands.entity(entity).insert(new.clone());
    }
}
