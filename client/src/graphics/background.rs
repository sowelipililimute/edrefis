use bevy::{prelude::*, window::PrimaryWindow};
use logic::field::Level;

use crate::{
    graphics::{assets::Backgrounds, layer},
    state::ClientState,
};

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(ClientState::InGame), spawn_background)
        .add_systems(Update, fit_to_window)
        .add_systems(Update, update_background);
}

#[derive(Component)]
struct Background;

fn spawn_background(mut commands: Commands, backgrounds: Res<Backgrounds>) {
    commands.spawn((
        Background,
        Sprite::from_image(backgrounds.0[0].clone()),
        Transform::from_xyz(0., 0., layer::BACKGROUND),
        DespawnOnExit(ClientState::InGame),
    ));
}

fn fit_to_window(
    window: Single<Ref<Window>, With<PrimaryWindow>>,
    mut background: Single<&mut Sprite, With<Background>>,
) {
    background.custom_size = Some(window.size());
}

fn update_background(
    level: Query<&Level>,
    backgrounds: Res<Backgrounds>,
    mut background: Single<&mut Sprite, With<Background>>,
) {
    let Some(max) = level.iter().map(|it| it.0).max() else {
        return;
    };

    let mul = (max / 100) as usize;
    let image = &backgrounds.0[mul.min(backgrounds.0.len() - 1) as usize];
    if background.image != *image {
        background.image = image.clone();
    }
}
