use crate::ui::*;
use bevy::prelude::*;

#[derive(Component)]
struct ToastZone;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, spawn_toast_area);
}

fn spawn_toast_area(mut commands: Commands) {
    commands.spawn((
        ToastZone,
        Node {
            position_type: PositionType::Absolute,
            top: px(16),
            right: px(16),
            ..default()
        },
        GlobalZIndex(100),
        column(),
        spacing(8.),
    ));
}

pub trait ToastCommands {
    fn spawn_toast(&mut self, contents: impl Bundle);
}

impl<'w, 's> ToastCommands for Commands<'w, 's> {
    fn spawn_toast(&mut self, contents: impl Bundle) {
        self.queue(move |world: &mut World| {
            let Ok(zone) = world
                .query_filtered::<Entity, With<ToastZone>>()
                .single(world)
            else {
                return;
            };

            let toast = world
                .spawn((
                    ChildOf(zone),
                    background::color(colors::BLACK.with_alpha(0.8)),
                    padding_xy(12., 8.),
                ))
                .with_child(contents)
                .id();

            world
                .commands()
                .delayed()
                .secs(5.)
                .entity(toast)
                .try_despawn();
        });
    }
}
