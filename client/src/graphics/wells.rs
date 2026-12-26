use bevy::{prelude::*, sprite::Anchor, window::PrimaryWindow};
use logic::{
    field::{FieldSlot, FieldSlotOf, Level, NextPiece, SlotState, level_to_gravity},
    piece::Piece,
    profile::{Profile, SlotPlayer},
    well::{Block, BlockDirections, Well},
};

use crate::graphics::scaling::TileSize;
use crate::graphics::{
    ATLAS_COLS, GRID_COLS, GRID_PITCH, HUD_PANEL, P, TEXT_DIM, TEXT_TILE_PX, TILE_OUTLINE,
    TILE_SHADOW, WELL_BACKGROUND, assets::BoardAssets, grid_size, layer,
};

pub fn plugin(app: &mut App) {
    app.add_systems(Update, (spawn_fields, spawn_pieces, fit_to_window).chain())
        .add_systems(
            Update,
            (
                draw_well_tiles,
                draw_next_piece,
                draw_active_piece,
                (draw_hud, draw_player_names, size_hud_text)
                    .chain()
                    .after(spawn_pieces),
            ),
        );
}

#[derive(Component, Clone, Debug)]
pub struct WellVisuals {
    root: Entity,
    tiles: Entity,
    hud: WellHud,
}

#[derive(Component, Clone, Debug)]
pub struct SlotVisuals {
    active: Entity,
    preview: Entity,
    name: Option<Entity>,
}

#[derive(Clone, Debug)]
pub struct WellHud {
    gravity: Entity,
    gravity_unit: Entity,
    level: Entity,
    next_level: Entity,
}

#[derive(Component)]
struct HudTextSize(f32);

const NAME_TEXT_SIZE: f32 = 24.;
const NAME_MAX_TILES: f32 = 6.5;

fn at<T, R: AsRef<[T]>>(rows: &[R], x: i32, y: i32) -> Option<&T> {
    let row = rows.get(usize::try_from(y).ok()?)?;
    row.as_ref().get(usize::try_from(x).ok()?)
}

fn tile_index(color: Block, directions: BlockDirections) -> usize {
    let row = match color {
        Block::Red => 0,
        Block::Orange => 1,
        Block::Yellow => 2,
        Block::Green => 3,
        Block::Cyan => 4,
        Block::Blue => 5,
        Block::Purple => 6,
    };
    row * ATLAS_COLS + directions.bits() as usize
}

fn tile_position(position: Vec2, z: f32) -> Vec3 {
    Vec3::new(position.x, -position.y, z)
}

fn placed(sprite: Sprite, position: Vec2, z: f32) -> impl Bundle {
    (
        sprite,
        Anchor::TOP_LEFT,
        Transform::from_translation(tile_position(position, z)),
    )
}

fn spawn_layer(commands: &mut Commands, parent: Entity, origin: Vec2, layer: f32) -> Entity {
    commands
        .spawn((
            ChildOf(parent),
            Transform::from_translation(tile_position(origin, layer)),
            Visibility::default(),
        ))
        .id()
}

fn spawn_pieces(
    mut commands: Commands,
    q_added_pieces: Query<(Entity, &FieldSlotOf, &FieldSlot, Has<SlotPlayer>), Added<SlotState>>,
    q_well: Query<(Entity, &Well, &WellVisuals)>,
    assets: Res<BoardAssets>,
    tile_size: Res<TileSize>,
) -> Result {
    for (piece, slot_of, slot, has_player) in &q_added_pieces {
        let (well_uid, well, well_visuals) = q_well.get(slot_of.0)?;
        let frame_size = Vec2::new(well.cols() as f32 + 2., well.visible_rows() as f32 + 2.);
        let name_height = if has_player { 1. } else { 0. };
        let next_origin = Vec2::new(
            slot.piece_spawn_x as f32 - frame_size.x / 2. + 1.,
            frame_size.y / -2. - 5. + name_height,
        );
        let next_panel = Vec2::new(8., 3.);

        let active_piece = spawn_layer(&mut commands, well_visuals.root, Vec2::ZERO, 0.);
        let next_piece = spawn_layer(&mut commands, well_uid, next_origin, layer::NEXT_PIECE);

        commands.spawn((
            ChildOf(well_uid),
            placed(
                Sprite {
                    color: WELL_BACKGROUND,
                    custom_size: Some(next_panel),
                    ..Sprite::from_image(assets.next_gradient.clone())
                },
                Vec2::new(next_origin.x + next_panel.x / -2. + 2., next_origin.y + 0.5),
                layer::WELL_BACKGROUND,
            ),
        ));

        let name = if has_player {
            let name = commands
                .spawn((
                    ChildOf(well_uid),
                    Transform {
                        translation: tile_position(
                            Vec2::new(next_origin.x + 2., next_origin.y - 0.25),
                            layer::HUD,
                        ),
                        scale: Vec2::splat(tile_size.0.max(1.).recip()).extend(1.),
                        ..default()
                    },
                    Text2d::default(),
                    TextFont {
                        font: (&assets.medium).into(),
                        ..default()
                    },
                    TextColor(Color::WHITE),
                    HudTextSize(NAME_TEXT_SIZE),
                    Anchor::CENTER,
                ))
                .id();
            Some(name)
        } else {
            None
        };

        commands.entity(piece).insert(SlotVisuals {
            active: active_piece,
            preview: next_piece,
            name,
        });
    }

    Ok(())
}

fn draw_player_names(
    slots: Query<(&SlotPlayer, &SlotVisuals)>,
    profiles: Query<&Profile>,
    mut labels: Query<(&mut Text2d, &mut HudTextSize)>,
) {
    for (player, name) in &slots {
        let Ok(profile) = profiles.get(player.0) else {
            continue;
        };
        let Some(name) = name.name else {
            continue;
        };
        let Ok((mut text, mut size)) = labels.get_mut(name) else {
            continue;
        };
        if text.0 != profile.username {
            let estimated_ems = profile.username.chars().count() as f32 * 0.65;
            size.0 = (NAME_MAX_TILES * TEXT_TILE_PX / estimated_ems).min(NAME_TEXT_SIZE);
            text.0 = profile.username.clone();
        }
    }
}

fn spawn_fields(
    mut commands: Commands,
    added_fields: Query<(Entity, &Well), Added<Well>>,
    assets: Res<BoardAssets>,
) {
    for (field, well) in &added_fields {
        let origin = Vec2::new(
            well.cols() as f32 / -2.,
            well.visible_rows() as f32 / -2. - 1.,
        );
        let frame_size = Vec2::new(well.cols() as f32 + 2., well.visible_rows() as f32 + 2.);
        let hud_origin = Vec2::new(
            frame_size.x / 2. + 1.,
            frame_size.y / -2. + HUD_PANEL.y / 2.,
        );
        let well_root = spawn_layer(&mut commands, field, origin, 0.);
        commands.spawn((
            ChildOf(well_root),
            placed(
                Sprite::from_color(
                    WELL_BACKGROUND,
                    Vec2::new(well.cols() as f32, well.visible_rows() as f32),
                ),
                Vec2::Y,
                layer::WELL_BACKGROUND,
            ),
        ));
        commands.spawn((
            ChildOf(field),
            placed(
                Sprite {
                    custom_size: Some(frame_size),
                    image_mode: SpriteImageMode::Sliced(TextureSlicer {
                        border: BorderRect::all(8.),
                        max_corner_scale: P,
                        ..default()
                    }),
                    ..Sprite::from_image(assets.frame.clone())
                },
                frame_size / -2.,
                layer::FRAME,
            ),
        ));
        commands.spawn((
            ChildOf(field),
            placed(
                Sprite {
                    color: WELL_BACKGROUND,
                    custom_size: Some(HUD_PANEL),
                    ..Sprite::from_image(assets.hud_gradient.clone())
                },
                Vec2::new(frame_size.x / 2., frame_size.y / -2.),
                layer::WELL_BACKGROUND,
            ),
        ));
        let tiles = spawn_layer(&mut commands, well_root, Vec2::ZERO, 0.);

        let text_style = |font: &Handle<Font>, size: f32, color: Color| {
            (
                TextFont {
                    font: font.into(),
                    ..default()
                },
                TextColor(color),
                HudTextSize(size),
            )
        };
        let label = || text_style(&assets.medium, 24., TEXT_DIM);
        let value = || text_style(&assets.bold, 32., Color::WHITE);

        let hud = commands
            .spawn((
                ChildOf(field),
                Transform::from_translation(tile_position(hud_origin, layer::HUD)),
                Text2d::new("Gravity\n"),
                label(),
                Anchor::CENTER_LEFT,
            ))
            .id();
        let mut span = |text: &str, style| {
            commands
                .spawn((ChildOf(hud), TextSpan::new(text), style))
                .id()
        };

        let gravity = span("", value());
        let gravity_unit = span("", label());
        span("\nLevel\n", label());
        let level = span("", value());
        let next_level = span("", label());

        let mut field_commands = commands.entity(field);
        field_commands.insert((
            Transform::default(),
            Visibility::default(),
            WellVisuals {
                root: well_root,
                tiles,
                hud: WellHud {
                    gravity,
                    gravity_unit,
                    level,
                    next_level,
                },
            },
        ));
    }
}

fn edge_rect(dx: i32, dy: i32) -> (Vec2, Vec2) {
    let pos = |d: i32| if d > 0 { 1. - P } else { 0. };
    let len = |d: i32| if d != 0 { P } else { 1. };
    (Vec2::new(pos(dx), pos(dy)), Vec2::new(len(dx), len(dy)))
}

fn piece_cells(piece: &Piece) -> impl Iterator<Item = (Vec2, usize)> {
    let map = piece.rotations.piece_map()[piece.rotation];
    let color = piece.color;

    map.iter().enumerate().flat_map(move |(i, row)| {
        row.iter()
            .enumerate()
            .filter(|(_, filled)| **filled)
            .map(move |(j, _)| {
                let check = |dx, dy| {
                    at(map, j as i32 + dx, i as i32 + dy)
                        .copied()
                        .unwrap_or(false)
                };
                let directions =
                    BlockDirections::new(check(0, -1), check(0, 1), check(-1, 0), check(1, 0));

                (Vec2::new(j as f32, i as f32), tile_index(color, directions))
            })
    })
}

fn draw_next_piece(
    mut commands: Commands,
    wells: Query<(&NextPiece, &SlotVisuals), Or<(Changed<NextPiece>, Changed<SlotVisuals>)>>,
    assets: Res<BoardAssets>,
) {
    for (next, slot_visuals) in &wells {
        let mut next_piece_commands = commands.entity(slot_visuals.preview);
        next_piece_commands
            .despawn_children()
            .with_children(|parent| {
                for (offset, index) in piece_cells(&next.0) {
                    parent.spawn((placed(assets.sprite(index), offset, 0.),));
                }
            });
    }
}

fn draw_active_piece(
    mut commands: Commands,
    wells: Query<(&SlotState, &SlotVisuals), Or<(Changed<SlotState>, Changed<SlotVisuals>)>>,
    mut q_xform: Query<&mut Transform>,
    assets: Res<BoardAssets>,
) -> Result {
    for (state, slot_visuals) in &wells {
        let mut active_piece_commands = commands.entity(slot_visuals.active);
        active_piece_commands.despawn_children();
        let SlotState::ActivePiece { piece } = state else {
            continue;
        };
        let mut active_piece_xform = q_xform.get_mut(slot_visuals.active)?;

        let fade = Color::linear_rgba(0., 0., 0., 0.8 * (1. - piece.ticks_to_lock as f32 / 30.));

        active_piece_xform.translation =
            tile_position(Vec2::new(piece.x as f32, piece.y as f32), 0.);
        active_piece_commands.with_children(|parent| {
            for (offset, index) in piece_cells(&piece) {
                parent.spawn(placed(assets.sprite(index), offset, layer::ACTIVE_PIECE));
                parent.spawn(placed(
                    Sprite::from_color(fade, Vec2::ONE),
                    offset,
                    layer::LOCK_FADE,
                ));
            }
        });
    }

    Ok(())
}

fn draw_hud(
    levels: Query<(&Level, &WellVisuals), Or<(Changed<Level>, Changed<WellVisuals>)>>,
    mut spans: Query<(&mut TextSpan, &mut HudTextSize)>,
) -> Result {
    for (level, well_visuals) in &levels {
        let gravity = level_to_gravity(level.0);
        let (amount, unit, unit_size) = if gravity >= 256 {
            (gravity / 256, "G", 32.)
        } else {
            (gravity / 2, " /128", 24.)
        };

        for (entity, text) in [
            (well_visuals.hud.gravity, amount.to_string()),
            (well_visuals.hud.gravity_unit, unit.to_string()),
            (well_visuals.hud.level, level.0.to_string()),
            (
                well_visuals.hud.next_level,
                format!(" /{}", (level.0 / 100 + 1) * 100),
            ),
        ] {
            if let Ok((mut span, _)) = spans.get_mut(entity) {
                span.0 = text;
            }
        }
        if let Ok((_, mut size)) = spans.get_mut(well_visuals.hud.gravity_unit) {
            size.0 = unit_size;
        }
    }
    Ok(())
}

fn size_hud_text(tile_size: Res<TileSize>, mut fonts: Query<(Ref<HudTextSize>, &mut TextFont)>) {
    for (size, mut font) in &mut fonts {
        if tile_size.is_changed() || size.is_changed() {
            font.font_size = FontSize::Px(size.0 * tile_size.0 / TEXT_TILE_PX);
        }
    }
}

fn draw_well_tiles(
    mut commands: Commands,
    wells: Query<(&Well, &WellVisuals), Or<(Changed<Well>, Changed<WellVisuals>)>>,
    assets: Res<BoardAssets>,
) {
    for (well, well_visuals) in &wells {
        let mut tiles_commands = commands.entity(well_visuals.tiles);
        tiles_commands.despawn_children().with_children(|parent| {
            for (i, row) in well.blocks.iter().enumerate() {
                for (j, tile) in row.iter().enumerate() {
                    let Some(tile) = tile else { continue };
                    let (x, y) = (j as i32, i as i32);
                    let cell = Vec2::new(j as f32, i as f32);

                    let fetch = |dx, dy| {
                        at(&well.blocks, x + dx, y + dy)
                            .and_then(|b| b.as_ref())
                            .filter(|b| b.color == tile.color)
                            .map(|b| b.directions)
                    };
                    let directions = tile.directions.match_with(
                        fetch(0, -1),
                        fetch(0, 1),
                        fetch(-1, 0),
                        fetch(1, 0),
                    );

                    parent.spawn(placed(
                        assets.sprite(tile_index(tile.color, directions)),
                        cell,
                        layer::TILES,
                    ));
                    parent.spawn(placed(
                        Sprite::from_color(TILE_SHADOW, Vec2::ONE),
                        cell,
                        layer::SHADOW,
                    ));

                    let empty = |dx, dy| matches!(at(&well.blocks, x + dx, y + dy), Some(None));
                    let edges = [(0, -1), (0, 1), (-1, 0), (1, 0)]
                        .into_iter()
                        .filter(|&(dx, dy)| empty(dx, dy));
                    let corners = [(-1, -1), (1, -1), (-1, 1), (1, 1)]
                        .into_iter()
                        .filter(|&(dx, dy)| !empty(dx, 0) && !empty(0, dy) && empty(dx, dy));

                    for (dx, dy) in edges.chain(corners) {
                        let (offset, size) = edge_rect(dx, dy);
                        parent.spawn(placed(
                            Sprite::from_color(TILE_OUTLINE, size),
                            cell + offset,
                            layer::OUTLINE,
                        ));
                    }
                }
            }
        });
    }
}

fn grid_position(index: usize, grid: UVec2) -> Vec2 {
    let cell = Vec2::new((index % GRID_COLS) as f32, (index / GRID_COLS) as f32);
    (cell - (grid.as_vec2() - 1.) / 2.) * GRID_PITCH
}

fn fit_to_window(
    window: Single<Ref<Window>, With<PrimaryWindow>>,
    mut q_boards: Query<Mut<Transform>, With<Well>>,
    mut hud_roots: Query<&mut Transform, (With<Text2d>, With<HudTextSize>, Without<Well>)>,
    tile_size: Res<TileSize>,
) {
    if !(window.is_changed() || tile_size.is_changed() || q_boards.iter().any(|it| it.is_added())) {
        return;
    }

    let physical = window.physical_size().as_vec2();
    let scale_factor = window.scale_factor();
    let half = physical / 2.;
    let snap = (half.floor() - half) * Vec2::new(1., -1.) / scale_factor;
    let grid = grid_size(q_boards.count());

    for (idx, mut xform) in q_boards.iter_mut().enumerate() {
        let position = grid_position(idx, grid) * tile_size.0;
        xform.translation = snap.extend(0.) + tile_position(position, 0.);
        xform.scale = Vec3::new(tile_size.0, tile_size.0, 1.);
    }

    if tile_size.0 > 0. {
        let inverse = tile_size.0.recip();
        for mut hud in &mut hud_roots {
            hud.scale = Vec3::new(inverse, inverse, 1.);
        }
    }
}
