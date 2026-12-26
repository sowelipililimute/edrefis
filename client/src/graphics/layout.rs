use bevy::math::{Rect, Vec2};
use logic::{field::FieldSlot, well::Well};

const HUD_SIZE: Vec2 = Vec2::new(9., 7.5);
const PREVIEW_SIZE: Vec2 = Vec2::new(8., 3.);

#[derive(Clone, Debug)]
pub struct BoardLayout {
    pub visible: Rect,
    pub frame: Rect,
    pub hud: Rect,
    pub tile_origin: Vec2,
}

#[derive(Clone, Debug)]
pub struct PreviewLayout {
    pub origin: Vec2,
    pub panel: Rect,
    pub name: Option<Vec2>,
}

impl BoardLayout {
    pub fn new(well: &Well) -> Self {
        let size = Vec2::new(well.cols() as f32, well.visible_rows() as f32);
        let visible = Rect::from_center_size(Vec2::ZERO, size);
        let frame = visible.inflate(1.);
        let top_right = Vec2::new(frame.max.x, frame.min.y);

        Self {
            visible,
            frame,
            hud: Rect::from_corners(top_right, top_right + HUD_SIZE),
            tile_origin: visible.min - Vec2::Y * well.hidden_rows as f32,
        }
    }

    pub fn hud_text(&self) -> Vec2 {
        Vec2::new(self.hud.min.x + 1., self.hud.center().y)
    }

    pub fn preview(&self, slot: &FieldSlot, has_player: bool) -> PreviewLayout {
        let above_frame = if has_player { 4. } else { 5. };
        let origin = Vec2::new(
            self.visible.min.x + slot.piece_spawn_x as f32,
            self.frame.min.y - above_frame,
        );
        let center = origin + Vec2::splat(2.);

        PreviewLayout {
            origin,
            panel: Rect::from_center_size(center, PREVIEW_SIZE),
            name: has_player.then_some(Vec2::new(center.x, origin.y - 0.25)),
        }
    }
}
