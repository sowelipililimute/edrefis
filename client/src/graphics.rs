// SPDX-FileCopyrightText: 2024 Janet Blackquill <uhhadd@gmail.com>
//
// SPDX-License-Identifier: MPL-2.0

use bevy::{
    asset::embedded_asset,
    image::{ImageLoaderSettings, ImageSampler},
    prelude::*,
    sprite::Anchor,
    window::PrimaryWindow,
};
use logic::{
    field::{GameState, Level, level_to_gravity},
    piece::Piece,
    well::{Block, BlockDirections, Tile, WELL_COLS, WELL_ROWS, Well},
};

use crate::input::LocalPlayer;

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
const HUD_ORIGIN: Vec2 = Vec2::new(FRAME_SIZE.x / 2. + 1., FRAME_SIZE.y / -2.);
const ATLAS_COLS: usize = 16;
const ATLAS_ROWS: usize = 8;
const TILE_TEXELS: u32 = 8;
const PIECE_CELLS: usize = 4;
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

macro_rules! embed_assets {
    ($app:expr, $($path:literal),* $(,)?) => {
        $(embedded_asset!($app, $path);)*
    };
}

pub struct GameViewPlugin;

impl Plugin for GameViewPlugin {
    fn build(&self, app: &mut App) {
        embed_assets!(
            app,
            "gfx/tiles.png",
            "gfx/frame.png",
            "gfx/level000.png",
            "gfx/level100.png",
            "gfx/level200.png",
            "gfx/level300.png",
            "gfx/level400.png",
            "gfx/level500.png",
            "gfx/level600.png",
            "gfx/level700.png",
            "gfx/level800.png",
            "gfx/level900.png",
            "gfx/level1000.png",
            "font/HankenGrotesk-Medium.ttf",
            "font/HankenGrotesk-Bold.ttf",
        );

        app.insert_resource(ClearColor(Color::BLACK))
            .init_resource::<TileSize>()
            .init_resource::<Boards>()
            .add_systems(Startup, setup)
            .add_systems(
                Update,
                (
                    (despawn_boards, spawn_boards).chain(),
                    (
                        (fit_to_window, draw_hud, size_hud_text).chain(),
                        draw_background,
                        draw_wells,
                        draw_active_pieces,
                        draw_next_pieces,
                    ),
                )
                    .chain(),
            );
    }
}

#[derive(Resource, Default, PartialEq)]
struct TileSize(f32);

#[derive(Resource)]
struct BoardAssets {
    image: Handle<Image>,
    layout: Handle<TextureAtlasLayout>,
    frame: Handle<Image>,
    medium: Handle<Font>,
    bold: Handle<Font>,
}

impl BoardAssets {
    fn sprite(&self, index: usize) -> Sprite {
        Sprite {
            custom_size: Some(Vec2::ONE),
            ..Sprite::from_atlas_image(
                self.image.clone(),
                TextureAtlas {
                    layout: self.layout.clone(),
                    index,
                },
            )
        }
    }
}

#[derive(Resource)]
struct Backgrounds(Vec<Handle<Image>>);

#[derive(Component)]
struct Background;

#[derive(Resource, Default)]
struct Boards(Vec<Board>);

struct Board {
    field: Entity,
    root: Entity,
    scaled: Entity,
    well: Entity,
    active: [Entity; PIECE_CELLS],
    fades: [Entity; PIECE_CELLS],
    next: [Entity; PIECE_CELLS],
    hud: Hud,
}

struct Hud {
    root: Entity,
    gravity: Entity,
    gravity_unit: Entity,
    level: Entity,
    next_level: Entity,
}

#[derive(Component, Default)]
struct DrawnWell(Option<[[Option<Tile>; WELL_COLS]; WELL_ROWS]>);

#[derive(Component)]
struct HudTextSize(f32);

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

fn at<T, R: AsRef<[T]>>(rows: &[R], x: i32, y: i32) -> Option<&T> {
    let row = rows.get(usize::try_from(y).ok()?)?;
    row.as_ref().get(usize::try_from(x).ok()?)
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

fn setup(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let pixel_art = |path: &'static str| -> Handle<Image> {
        assets
            .load_builder()
            .with_settings(|settings: &mut ImageLoaderSettings| {
                settings.sampler = ImageSampler::nearest();
            })
            .load(path)
    };

    commands.insert_resource(BoardAssets {
        image: pixel_art("embedded://client/gfx/tiles.png"),
        frame: pixel_art("embedded://client/gfx/frame.png"),
        medium: assets.load("embedded://client/font/HankenGrotesk-Medium.ttf"),
        bold: assets.load("embedded://client/font/HankenGrotesk-Bold.ttf"),
        layout: layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(TILE_TEXELS),
            ATLAS_COLS as u32,
            ATLAS_ROWS as u32,
            None,
            None,
        )),
    });

    let backgrounds: Vec<Handle<Image>> = (0..BACKGROUND_COUNT)
        .map(|i| assets.load(format!("embedded://client/gfx/level{:03}.png", i * 100)))
        .collect();

    commands.spawn((Camera2d, Msaa::Off));

    commands.spawn((
        Background,
        Sprite::from_image(backgrounds[0].clone()),
        Transform::from_xyz(0., 0., layer::BACKGROUND),
    ));
    commands.insert_resource(Backgrounds(backgrounds));
}

fn despawn_boards(
    mut commands: Commands,
    mut removed: RemovedComponents<Well>,
    mut boards: ResMut<Boards>,
) {
    for field in removed.read() {
        if let Some(index) = boards.0.iter().position(|board| board.field == field) {
            let board = boards.0.remove(index);
            commands.entity(board.root).despawn();
        }
    }
}

fn spawn_boards(
    mut commands: Commands,
    fields: Query<Entity, Added<Well>>,
    assets: Res<BoardAssets>,
    mut boards: ResMut<Boards>,
) {
    for field in &fields {
        boards.0.push(spawn_board(&mut commands, &assets, field));
    }
}

fn spawn_board(commands: &mut Commands, assets: &BoardAssets, field: Entity) -> Board {
    let root = commands
        .spawn((Transform::default(), Visibility::default()))
        .id();
    let scaled = commands
        .spawn((Transform::default(), Visibility::default(), ChildOf(root)))
        .id();

    commands.spawn((
        ChildOf(scaled),
        placed(
            Sprite::from_color(WELL_BACKGROUND, Vec2::new(WELL_COLS as f32, VISIBLE_ROWS)),
            WELL_ORIGIN + Vec2::Y,
            layer::WELL_BACKGROUND,
        ),
    ));
    commands.spawn((
        ChildOf(scaled),
        placed(
            Sprite {
                custom_size: Some(FRAME_SIZE),
                ..Sprite::from_image(assets.frame.clone())
            },
            FRAME_SIZE / -2.,
            layer::FRAME,
        ),
    ));
    let well = commands
        .spawn((
            ChildOf(scaled),
            DrawnWell::default(),
            Transform::from_translation(tile_position(WELL_ORIGIN, 0.)),
            Visibility::default(),
        ))
        .id();

    let mut cells = |sprite: Sprite, z: f32| {
        [(); PIECE_CELLS].map(|_| {
            commands
                .spawn((
                    ChildOf(scaled),
                    Visibility::Hidden,
                    placed(sprite.clone(), Vec2::ZERO, z),
                ))
                .id()
        })
    };
    let active = cells(assets.sprite(0), layer::ACTIVE_PIECE);
    let fades = cells(Sprite::from_color(Color::NONE, Vec2::ONE), layer::LOCK_FADE);
    let next = cells(assets.sprite(0), layer::NEXT_PIECE);

    Board {
        field,
        root,
        scaled,
        well,
        active,
        fades,
        next,
        hud: spawn_hud(commands, assets, root),
    }
}

fn spawn_hud(commands: &mut Commands, assets: &BoardAssets, board: Entity) -> Hud {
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

    let root = commands
        .spawn((
            ChildOf(board),
            Text2d::new("Gravity\n"),
            label(),
            Anchor::TOP_LEFT,
        ))
        .id();
    let mut span = |text: &str, style| {
        commands
            .spawn((ChildOf(root), TextSpan::new(text), style))
            .id()
    };

    let gravity = span("", value());
    let gravity_unit = span("", label());
    span("\nLevel\n", label());
    let level = span("", value());
    let next_level = span("", label());

    Hud {
        root,
        gravity,
        gravity_unit,
        level,
        next_level,
    }
}

fn grid_size(boards: usize) -> UVec2 {
    UVec2::new(
        boards.clamp(1, GRID_COLS) as u32,
        boards.div_ceil(GRID_COLS).max(1) as u32,
    )
}

fn grid_position(index: usize, grid: UVec2) -> Vec2 {
    let cell = Vec2::new((index % GRID_COLS) as f32, (index / GRID_COLS) as f32);
    (cell - (grid.as_vec2() - 1.) / 2.) * GRID_PITCH
}

fn fit_to_window(
    window: Single<Ref<Window>, With<PrimaryWindow>>,
    boards: Res<Boards>,
    mut tile_size: ResMut<TileSize>,
    mut transforms: Query<&mut Transform>,
    mut background: Single<&mut Sprite, With<Background>>,
) {
    if !window.is_changed() && !boards.is_changed() {
        return;
    }

    let scale_factor = window.scale_factor();
    let physical = window.physical_size().as_vec2();
    let grid = grid_size(boards.0.len());
    let view = BOARD_VIEW + (grid.as_vec2() - 1.) * GRID_PITCH;
    let tile = (physical / view).min_element().floor().max(1.) / scale_factor;

    let half = physical / 2.;
    let snap = (half.floor() - half) * Vec2::new(1., -1.) / scale_factor;

    for (index, board) in boards.0.iter().enumerate() {
        if let Ok(mut root) = transforms.get_mut(board.root) {
            let position = grid_position(index, grid) * tile;
            root.translation = snap.extend(0.) + tile_position(position, 0.);
        }
        if let Ok(mut scaled) = transforms.get_mut(board.scaled) {
            scaled.scale = Vec3::new(tile, tile, 1.);
        }
        if let Ok(mut hud) = transforms.get_mut(board.hud.root) {
            hud.translation = tile_position(HUD_ORIGIN * tile, layer::HUD);
        }
    }
    background.custom_size = Some(window.size());
    tile_size.set_if_neq(TileSize(tile));
}

fn draw_background(
    boards: Res<Boards>,
    levels: Query<&Level, With<LocalPlayer>>,
    backgrounds: Res<Backgrounds>,
    mut background: Single<&mut Sprite, With<Background>>,
) {
    let Some(level) = boards.0.iter().find_map(|b| levels.get(b.field).ok()) else {
        return;
    };
    let image = &backgrounds.0[(level.0 / 100).min(BACKGROUND_COUNT - 1) as usize];
    if background.image != *image {
        background.image = image.clone();
    }
}

fn draw_wells(
    mut commands: Commands,
    boards: Res<Boards>,
    wells: Query<&Well>,
    mut drawn_wells: Query<&mut DrawnWell>,
    assets: Res<BoardAssets>,
) {
    for board in &boards.0 {
        let (Ok(well), Ok(mut drawn)) = (wells.get(board.field), drawn_wells.get_mut(board.well))
        else {
            continue;
        };
        if drawn.0 != Some(well.blocks) {
            drawn.0 = Some(well.blocks);
            draw_well(commands.entity(board.well), well, &assets);
        }
    }
}

fn draw_well(mut tiles: EntityCommands, well: &Well, assets: &BoardAssets) {
    tiles.despawn_children().with_children(|parent| {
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

fn set_tile(sprite: &mut Sprite, index: usize) {
    if let Some(atlas) = &mut sprite.texture_atlas {
        atlas.index = index;
    }
}

fn draw_active_pieces(
    boards: Res<Boards>,
    states: Query<&GameState>,
    mut cells: Query<(&mut Sprite, &mut Transform, &mut Visibility)>,
) {
    for board in &boards.0 {
        let Ok(GameState::ActivePiece { piece }) = states.get(board.field) else {
            for &cell in board.active.iter().chain(&board.fades) {
                if let Ok((_, _, mut visibility)) = cells.get_mut(cell) {
                    *visibility = Visibility::Hidden;
                }
            }
            continue;
        };

        let origin = WELL_ORIGIN + Vec2::new(piece.x as f32, piece.y as f32);
        let fade = Color::linear_rgba(0., 0., 0., 0.8 * (1. - piece.ticks_to_lock as f32 / 30.));

        for (((offset, index), &tile), &overlay) in
            piece_cells(piece).zip(&board.active).zip(&board.fades)
        {
            if let Ok((mut sprite, mut transform, mut visibility)) = cells.get_mut(tile) {
                set_tile(&mut sprite, index);
                transform.translation = tile_position(origin + offset, layer::ACTIVE_PIECE);
                *visibility = Visibility::Inherited;
            }
            if let Ok((mut sprite, mut transform, mut visibility)) = cells.get_mut(overlay) {
                sprite.color = fade;
                transform.translation = tile_position(origin + offset, layer::LOCK_FADE);
                *visibility = Visibility::Inherited;
            }
        }
    }
}

fn draw_next_pieces(
    boards: Res<Boards>,
    pieces: Query<&Piece, Changed<Piece>>,
    mut cells: Query<(&mut Sprite, &mut Transform, &mut Visibility)>,
) {
    for board in &boards.0 {
        let Ok(next) = pieces.get(board.field) else {
            continue;
        };
        for ((offset, index), &tile) in piece_cells(next).zip(&board.next) {
            if let Ok((mut sprite, mut transform, mut visibility)) = cells.get_mut(tile) {
                set_tile(&mut sprite, index);
                transform.translation = tile_position(NEXT_ORIGIN + offset, layer::NEXT_PIECE);
                *visibility = Visibility::Inherited;
            }
        }
    }
}

fn draw_hud(
    boards: Res<Boards>,
    levels: Query<&Level, Changed<Level>>,
    mut spans: Query<(&mut TextSpan, &mut HudTextSize)>,
) {
    for board in &boards.0 {
        let Ok(level) = levels.get(board.field) else {
            continue;
        };
        let gravity = level_to_gravity(level.0);
        let (amount, unit, unit_size) = if gravity >= 256 {
            (gravity / 256, "G", 32.)
        } else {
            (gravity / 2, " /128", 24.)
        };
        let hud = &board.hud;

        for (entity, text) in [
            (hud.gravity, amount.to_string()),
            (hud.gravity_unit, unit.to_string()),
            (hud.level, level.0.to_string()),
            (hud.next_level, format!(" /{}", (level.0 / 100 + 1) * 100)),
        ] {
            if let Ok((mut span, _)) = spans.get_mut(entity) {
                span.0 = text;
            }
        }
        if let Ok((_, mut size)) = spans.get_mut(hud.gravity_unit) {
            size.0 = unit_size;
        }
    }
}

fn size_hud_text(tile_size: Res<TileSize>, mut texts: Query<(Ref<HudTextSize>, &mut TextFont)>) {
    for (size, mut font) in &mut texts {
        if tile_size.is_changed() || size.is_changed() {
            font.font_size = FontSize::Px(size.0 * tile_size.0 / TEXT_TILE_PX);
        }
    }
}
