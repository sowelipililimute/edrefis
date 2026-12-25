use bevy::{
    prelude::*,
    ui_widgets::{Activate, observe},
};

pub fn on_activate<'a>(msg: impl Event<Trigger<'a>: Default> + Clone) -> impl Bundle {
    observe(move |_: On<Activate>, mut commands: Commands| {
        commands.trigger(msg.clone());
    })
}
