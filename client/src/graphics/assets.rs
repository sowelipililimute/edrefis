use bevy::{
    asset::RenderAssetUsages,
    image::{ImageLoaderSettings, ImageSampler},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use crate::graphics::{ATLAS_COLS, ATLAS_ROWS, BACKGROUND_COUNT, TILE_TEXELS};

#[derive(Resource)]
pub struct BoardAssets {
    pub image: Handle<Image>,
    pub layout: Handle<TextureAtlasLayout>,
    pub frame: Handle<Image>,
    pub hud_gradient: Handle<Image>,
    pub next_gradient: Handle<Image>,
    pub medium: Handle<Font>,
    pub bold: Handle<Font>,
}

impl BoardAssets {
    pub fn sprite(&self, index: usize) -> Sprite {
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
pub struct Backgrounds(pub Vec<Handle<Image>>);

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, load);
}

fn fade_right(t: f32) -> f32 {
    1. - t * t
}

fn fade_sides(t: f32) -> f32 {
    let edge_distance = 1. - (2. * t - 1.).abs();
    (edge_distance / 0.55).smoothstep(0., 1.)
}

fn gradient(alpha: fn(f32) -> f32) -> Image {
    const WIDTH: u32 = 64;
    let data = (0..WIDTH)
        .flat_map(|x| {
            let t = x as f32 / (WIDTH - 1) as f32;
            [255, 255, 255, (alpha(t) * 255.) as u8]
        })
        .collect();
    let size = Extent3d {
        width: WIDTH,
        height: 1,
        depth_or_array_layers: 1,
    };
    let mut image = Image::new(
        size,
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::linear();
    image
}

fn load(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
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
        image: pixel_art("gfx/tiles.png"),
        frame: pixel_art("gfx/frame.png"),
        hud_gradient: images.add(gradient(fade_right)),
        next_gradient: images.add(gradient(fade_sides)),
        medium: assets.load("font/HankenGrotesk-Medium.ttf"),
        bold: assets.load("font/HankenGrotesk-Bold.ttf"),
        layout: layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(TILE_TEXELS),
            ATLAS_COLS as u32,
            ATLAS_ROWS as u32,
            None,
            None,
        )),
    });

    let backgrounds: Vec<Handle<Image>> = (0..BACKGROUND_COUNT)
        .map(|i| assets.load(format!("gfx/level{:03}.png", i * 100)))
        .collect();

    commands.insert_resource(Backgrounds(backgrounds));
}
