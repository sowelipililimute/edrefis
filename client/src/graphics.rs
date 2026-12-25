// SPDX-FileCopyrightText: 2024 Janet Blackquill <uhhadd@gmail.com>
//
// SPDX-License-Identifier: MPL-2.0

use bevy::prelude::*;
use logic::well::{WELL_COLS, WELL_ROWS};

pub mod assets;
pub mod background;
pub mod scaling;
pub mod wells;

const P: f32 = 1. / 8.;
const WELL_BACKGROUND: Color = Color::linear_rgba(0., 0., 0., 0.8);
const TILE_SHADOW: Color = Color::linear_rgba(0., 0., 0., 0.5);
const TILE_OUTLINE: Color = Color::linear_rgba(0.9, 0.9, 0.9, 0.4);
const TEXT_DIM: Color = Color::srgba_u8(255, 255, 255, 180);
const GRID_COLS: usize = 4;
const GRID_PITCH: Vec2 = Vec2::new(22., 28.);
const BOARD_VIEW: Vec2 = Vec2::new(28., 32.);
const TEXT_TILE_PX: f32 = 20.;
const VISIBLE_ROWS: f32 = WELL_ROWS as f32 - 1.;
const FRAME_SIZE: Vec2 = Vec2::new(WELL_COLS as f32 + 2., VISIBLE_ROWS + 2.);
const WELL_ORIGIN: Vec2 = Vec2::new(WELL_COLS as f32 / -2., VISIBLE_ROWS / -2. - 1.);
const NEXT_ORIGIN: Vec2 = Vec2::new(-2., FRAME_SIZE.y / -2. - 5.);
const HUD_ORIGIN: Vec2 = Vec2::new(
    FRAME_SIZE.x / 2. + 1.,
    FRAME_SIZE.y / -2. + HUD_PANEL.y / 2.,
);
const HUD_PANEL: Vec2 = Vec2::new(9., 7.5);
const NEXT_PANEL: Vec2 = Vec2::new(FRAME_SIZE.x, 3.);
const ATLAS_COLS: usize = 16;
const ATLAS_ROWS: usize = 8;
const TILE_TEXELS: u32 = 8;
const BACKGROUND_COUNT: u32 = 11;

mod layer {
    pub const BACKGROUND: f32 = 0.;
    pub const WELL_BACKGROUND: f32 = 1.;
    pub const TILES: f32 = 2.;
    pub const ACTIVE_PIECE: f32 = 3.;
    pub const SHADOW: f32 = 4.;
    pub const OUTLINE: f32 = 5.;
    pub const LOCK_FADE: f32 = 6.;
    pub const FRAME: f32 = 7.;
    pub const NEXT_PIECE: f32 = 8.;
    pub const HUD: f32 = 9.;
}

pub fn grid_size(boards: usize) -> UVec2 {
    UVec2::new(
        boards.clamp(1, GRID_COLS) as u32,
        boards.div_ceil(GRID_COLS).max(1) as u32,
    )
}
