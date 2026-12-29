use bevy::{prelude::*, ui_widgets::observe};

#[derive(Copy, Clone, Debug, PartialEq, EntityEvent)]
pub struct Activate {
    #[event_target]
    pub triggered: Entity,
    pub activator: Option<Entity>,
}

#[derive(Event, Clone, Debug)]
pub struct Activated<M: Send + Sync> {
    pub message: M,
    pub activator: Option<Entity>,
}

pub fn on_activate(msg: impl Clone + Send + Sync + 'static) -> impl Bundle {
    observe(move |activate: On<Activate>, mut commands: Commands| {
        commands.trigger(Activated {
            message: msg.clone(),
            activator: activate.activator,
        });
    })
}
