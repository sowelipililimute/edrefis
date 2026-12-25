use bevy::{
    image::{ImageLoaderSettings, ImageSampler},
    prelude::*,
};

use crate::graphics::{ATLAS_COLS, ATLAS_ROWS, BACKGROUND_COUNT, TILE_TEXELS};

#[derive(Resource)]
pub struct BoardAssets {
    pub image: Handle<Image>,
    pub layout: Handle<TextureAtlasLayout>,
    pub frame: Handle<Image>,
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

fn load(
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
        image: pixel_art("gfx/tiles.png"),
        frame: pixel_art("gfx/frame.png"),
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
