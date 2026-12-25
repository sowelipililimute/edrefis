use bevy::{prelude::*, window::PrimaryWindow};
use logic::well::Well;

use crate::graphics::{BOARD_VIEW, GRID_PITCH, grid_size};

#[derive(Resource, Default, PartialEq)]
pub struct TileSize(pub f32);

pub fn plugin(app: &mut App) {
    app.init_resource::<TileSize>()
        .add_systems(Update, fit_to_window);
}

fn fit_to_window(
    window: Single<Ref<Window>, With<PrimaryWindow>>,
    q_boards: Query<&Transform, With<Well>>,
    mut tile_size: ResMut<TileSize>,
) {
    if !window.is_changed() {
        return;
    }

    let scale_factor = window.scale_factor();
    let physical = window.physical_size().as_vec2();
    let grid = grid_size(q_boards.count());
    let view = BOARD_VIEW + (grid.as_vec2() - 1.) * GRID_PITCH;
    let tile = (physical / view).min_element().floor().max(1.) / scale_factor;

    tile_size.set_if_neq(TileSize(tile));
}
