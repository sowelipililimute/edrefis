use std::collections::HashMap;

use bevy::{
    asset::RenderAssetUsages,
    image::{ImageLoaderSettings, ImageSampler},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use crate::{
    graphics::{ATLAS_COLS, ATLAS_ROWS, BACKGROUND_COUNT, TILE_TEXELS},
    scene::loader::LoadingAssets,
};

#[derive(Resource)]
pub struct KeyboardAssets {
    pub images: HashMap<KeyCode, Handle<Image>>,
}

const KEYBOARD_ASSETS: &[(KeyCode, &str)] = &[
    (KeyCode::Backquote, "gfx/controls/Keyboard/Backquote.png"),
    (KeyCode::Backslash, "gfx/controls/Keyboard/Backslash.png"),
    (
        KeyCode::BracketLeft,
        "gfx/controls/Keyboard/BracketLeft.png",
    ),
    (
        KeyCode::BracketRight,
        "gfx/controls/Keyboard/BracketRight.png",
    ),
    (KeyCode::Comma, "gfx/controls/Keyboard/Comma.png"),
    (KeyCode::Digit0, "gfx/controls/Keyboard/Digit0.png"),
    (KeyCode::Digit1, "gfx/controls/Keyboard/Digit1.png"),
    (KeyCode::Digit2, "gfx/controls/Keyboard/Digit2.png"),
    (KeyCode::Digit3, "gfx/controls/Keyboard/Digit3.png"),
    (KeyCode::Digit4, "gfx/controls/Keyboard/Digit4.png"),
    (KeyCode::Digit5, "gfx/controls/Keyboard/Digit5.png"),
    (KeyCode::Digit6, "gfx/controls/Keyboard/Digit6.png"),
    (KeyCode::Digit7, "gfx/controls/Keyboard/Digit7.png"),
    (KeyCode::Digit8, "gfx/controls/Keyboard/Digit8.png"),
    (KeyCode::Digit9, "gfx/controls/Keyboard/Digit9.png"),
    (KeyCode::Equal, "gfx/controls/Keyboard/Equal.png"),
    (
        KeyCode::IntlBackslash,
        "gfx/controls/Keyboard/IntlBackslash.png",
    ),
    (KeyCode::IntlRo, "gfx/controls/Keyboard/IntlRo.png"),
    (KeyCode::IntlYen, "gfx/controls/Keyboard/IntlYen.png"),
    (KeyCode::KeyA, "gfx/controls/Keyboard/KeyA.png"),
    (KeyCode::KeyB, "gfx/controls/Keyboard/KeyB.png"),
    (KeyCode::KeyC, "gfx/controls/Keyboard/KeyC.png"),
    (KeyCode::KeyD, "gfx/controls/Keyboard/KeyD.png"),
    (KeyCode::KeyE, "gfx/controls/Keyboard/KeyE.png"),
    (KeyCode::KeyF, "gfx/controls/Keyboard/KeyF.png"),
    (KeyCode::KeyG, "gfx/controls/Keyboard/KeyG.png"),
    (KeyCode::KeyH, "gfx/controls/Keyboard/KeyH.png"),
    (KeyCode::KeyI, "gfx/controls/Keyboard/KeyI.png"),
    (KeyCode::KeyJ, "gfx/controls/Keyboard/KeyJ.png"),
    (KeyCode::KeyK, "gfx/controls/Keyboard/KeyK.png"),
    (KeyCode::KeyL, "gfx/controls/Keyboard/KeyL.png"),
    (KeyCode::KeyM, "gfx/controls/Keyboard/KeyM.png"),
    (KeyCode::KeyN, "gfx/controls/Keyboard/KeyN.png"),
    (KeyCode::KeyO, "gfx/controls/Keyboard/KeyO.png"),
    (KeyCode::KeyP, "gfx/controls/Keyboard/KeyP.png"),
    (KeyCode::KeyQ, "gfx/controls/Keyboard/KeyQ.png"),
    (KeyCode::KeyR, "gfx/controls/Keyboard/KeyR.png"),
    (KeyCode::KeyS, "gfx/controls/Keyboard/KeyS.png"),
    (KeyCode::KeyT, "gfx/controls/Keyboard/KeyT.png"),
    (KeyCode::KeyU, "gfx/controls/Keyboard/KeyU.png"),
    (KeyCode::KeyV, "gfx/controls/Keyboard/KeyV.png"),
    (KeyCode::KeyW, "gfx/controls/Keyboard/KeyW.png"),
    (KeyCode::KeyX, "gfx/controls/Keyboard/KeyX.png"),
    (KeyCode::KeyY, "gfx/controls/Keyboard/KeyY.png"),
    (KeyCode::KeyZ, "gfx/controls/Keyboard/KeyZ.png"),
    (KeyCode::Minus, "gfx/controls/Keyboard/Minus.png"),
    (KeyCode::Period, "gfx/controls/Keyboard/Period.png"),
    (KeyCode::Quote, "gfx/controls/Keyboard/Quote.png"),
    (KeyCode::Semicolon, "gfx/controls/Keyboard/Semicolon.png"),
    (KeyCode::Slash, "gfx/controls/Keyboard/Slash.png"),
    (KeyCode::AltLeft, "gfx/controls/Keyboard/AltLeft.png"),
    (KeyCode::AltRight, "gfx/controls/Keyboard/AltRight.png"),
    (KeyCode::Backspace, "gfx/controls/Keyboard/Backspace.png"),
    (KeyCode::CapsLock, "gfx/controls/Keyboard/CapsLock.png"),
    (
        KeyCode::ContextMenu,
        "gfx/controls/Keyboard/ContextMenu.png",
    ),
    (
        KeyCode::ControlLeft,
        "gfx/controls/Keyboard/ControlLeft.png",
    ),
    (
        KeyCode::ControlRight,
        "gfx/controls/Keyboard/ControlRight.png",
    ),
    (KeyCode::Enter, "gfx/controls/Keyboard/Enter.png"),
    (KeyCode::SuperLeft, "gfx/controls/Keyboard/SuperLeft.png"),
    (KeyCode::SuperRight, "gfx/controls/Keyboard/SuperRight.png"),
    (KeyCode::ShiftLeft, "gfx/controls/Keyboard/ShiftLeft.png"),
    (KeyCode::ShiftRight, "gfx/controls/Keyboard/ShiftRight.png"),
    (KeyCode::Space, "gfx/controls/Keyboard/Space.png"),
    (KeyCode::Tab, "gfx/controls/Keyboard/Tab.png"),
    (KeyCode::Convert, "gfx/controls/Keyboard/Convert.png"),
    (KeyCode::KanaMode, "gfx/controls/Keyboard/KanaMode.png"),
    (KeyCode::Lang1, "gfx/controls/Keyboard/Lang1.png"),
    (KeyCode::Lang2, "gfx/controls/Keyboard/Lang2.png"),
    (KeyCode::Lang3, "gfx/controls/Keyboard/Lang3.png"),
    (KeyCode::Lang4, "gfx/controls/Keyboard/Lang4.png"),
    (KeyCode::Lang5, "gfx/controls/Keyboard/Lang5.png"),
    (KeyCode::NonConvert, "gfx/controls/Keyboard/NonConvert.png"),
    (KeyCode::Delete, "gfx/controls/Keyboard/Delete.png"),
    (KeyCode::End, "gfx/controls/Keyboard/End.png"),
    (KeyCode::Help, "gfx/controls/Keyboard/Help.png"),
    (KeyCode::Home, "gfx/controls/Keyboard/Home.png"),
    (KeyCode::Insert, "gfx/controls/Keyboard/Insert.png"),
    (KeyCode::PageDown, "gfx/controls/Keyboard/PageDown.png"),
    (KeyCode::PageUp, "gfx/controls/Keyboard/PageUp.png"),
    (KeyCode::ArrowDown, "gfx/controls/Keyboard/ArrowDown.png"),
    (KeyCode::ArrowLeft, "gfx/controls/Keyboard/ArrowLeft.png"),
    (KeyCode::ArrowRight, "gfx/controls/Keyboard/ArrowRight.png"),
    (KeyCode::ArrowUp, "gfx/controls/Keyboard/ArrowUp.png"),
    (KeyCode::NumLock, "gfx/controls/Keyboard/NumLock.png"),
    (KeyCode::Numpad0, "gfx/controls/Keyboard/Numpad0.png"),
    (KeyCode::Numpad1, "gfx/controls/Keyboard/Numpad1.png"),
    (KeyCode::Numpad2, "gfx/controls/Keyboard/Numpad2.png"),
    (KeyCode::Numpad3, "gfx/controls/Keyboard/Numpad3.png"),
    (KeyCode::Numpad4, "gfx/controls/Keyboard/Numpad4.png"),
    (KeyCode::Numpad5, "gfx/controls/Keyboard/Numpad5.png"),
    (KeyCode::Numpad6, "gfx/controls/Keyboard/Numpad6.png"),
    (KeyCode::Numpad7, "gfx/controls/Keyboard/Numpad7.png"),
    (KeyCode::Numpad8, "gfx/controls/Keyboard/Numpad8.png"),
    (KeyCode::Numpad9, "gfx/controls/Keyboard/Numpad9.png"),
    (KeyCode::NumpadAdd, "gfx/controls/Keyboard/NumpadAdd.png"),
    (
        KeyCode::NumpadBackspace,
        "gfx/controls/Keyboard/NumpadBackspace.png",
    ),
    (
        KeyCode::NumpadClear,
        "gfx/controls/Keyboard/NumpadClear.png",
    ),
    (
        KeyCode::NumpadClearEntry,
        "gfx/controls/Keyboard/NumpadClearEntry.png",
    ),
    (
        KeyCode::NumpadComma,
        "gfx/controls/Keyboard/NumpadComma.png",
    ),
    (
        KeyCode::NumpadDecimal,
        "gfx/controls/Keyboard/NumpadDecimal.png",
    ),
    (
        KeyCode::NumpadDivide,
        "gfx/controls/Keyboard/NumpadDivide.png",
    ),
    (
        KeyCode::NumpadEnter,
        "gfx/controls/Keyboard/NumpadEnter.png",
    ),
    (
        KeyCode::NumpadEqual,
        "gfx/controls/Keyboard/NumpadEqual.png",
    ),
    (KeyCode::NumpadHash, "gfx/controls/Keyboard/NumpadHash.png"),
    (
        KeyCode::NumpadMemoryAdd,
        "gfx/controls/Keyboard/NumpadMemoryAdd.png",
    ),
    (
        KeyCode::NumpadMemoryClear,
        "gfx/controls/Keyboard/NumpadMemoryClear.png",
    ),
    (
        KeyCode::NumpadMemoryRecall,
        "gfx/controls/Keyboard/NumpadMemoryRecall.png",
    ),
    (
        KeyCode::NumpadMemoryStore,
        "gfx/controls/Keyboard/NumpadMemoryStore.png",
    ),
    (
        KeyCode::NumpadMemorySubtract,
        "gfx/controls/Keyboard/NumpadMemorySubtract.png",
    ),
    (
        KeyCode::NumpadMultiply,
        "gfx/controls/Keyboard/NumpadMultiply.png",
    ),
    (
        KeyCode::NumpadParenLeft,
        "gfx/controls/Keyboard/NumpadParenLeft.png",
    ),
    (
        KeyCode::NumpadParenRight,
        "gfx/controls/Keyboard/NumpadParenRight.png",
    ),
    (KeyCode::NumpadStar, "gfx/controls/Keyboard/NumpadStar.png"),
    (
        KeyCode::NumpadSubtract,
        "gfx/controls/Keyboard/NumpadSubtract.png",
    ),
    (KeyCode::Escape, "gfx/controls/Keyboard/Escape.png"),
    (KeyCode::Fn, "gfx/controls/Keyboard/Fn.png"),
    (KeyCode::FnLock, "gfx/controls/Keyboard/FnLock.png"),
    (
        KeyCode::PrintScreen,
        "gfx/controls/Keyboard/PrintScreen.png",
    ),
    (KeyCode::ScrollLock, "gfx/controls/Keyboard/ScrollLock.png"),
    (KeyCode::Pause, "gfx/controls/Keyboard/Pause.png"),
    (
        KeyCode::BrowserBack,
        "gfx/controls/Keyboard/BrowserBack.png",
    ),
    (
        KeyCode::BrowserFavorites,
        "gfx/controls/Keyboard/BrowserFavorites.png",
    ),
    (
        KeyCode::BrowserForward,
        "gfx/controls/Keyboard/BrowserForward.png",
    ),
    (
        KeyCode::BrowserHome,
        "gfx/controls/Keyboard/BrowserHome.png",
    ),
    (
        KeyCode::BrowserRefresh,
        "gfx/controls/Keyboard/BrowserRefresh.png",
    ),
    (
        KeyCode::BrowserSearch,
        "gfx/controls/Keyboard/BrowserSearch.png",
    ),
    (
        KeyCode::BrowserStop,
        "gfx/controls/Keyboard/BrowserStop.png",
    ),
    (KeyCode::Eject, "gfx/controls/Keyboard/Eject.png"),
    (KeyCode::LaunchApp1, "gfx/controls/Keyboard/LaunchApp1.png"),
    (KeyCode::LaunchApp2, "gfx/controls/Keyboard/LaunchApp2.png"),
    (KeyCode::LaunchMail, "gfx/controls/Keyboard/LaunchMail.png"),
    (
        KeyCode::MediaPlayPause,
        "gfx/controls/Keyboard/MediaPlayPause.png",
    ),
    (
        KeyCode::MediaSelect,
        "gfx/controls/Keyboard/MediaSelect.png",
    ),
    (KeyCode::MediaStop, "gfx/controls/Keyboard/MediaStop.png"),
    (
        KeyCode::MediaTrackNext,
        "gfx/controls/Keyboard/MediaTrackNext.png",
    ),
    (
        KeyCode::MediaTrackPrevious,
        "gfx/controls/Keyboard/MediaTrackPrevious.png",
    ),
    (KeyCode::Power, "gfx/controls/Keyboard/Power.png"),
    (KeyCode::Sleep, "gfx/controls/Keyboard/Sleep.png"),
    (
        KeyCode::AudioVolumeDown,
        "gfx/controls/Keyboard/AudioVolumeDown.png",
    ),
    (
        KeyCode::AudioVolumeMute,
        "gfx/controls/Keyboard/AudioVolumeMute.png",
    ),
    (
        KeyCode::AudioVolumeUp,
        "gfx/controls/Keyboard/AudioVolumeUp.png",
    ),
    (KeyCode::WakeUp, "gfx/controls/Keyboard/WakeUp.png"),
    (KeyCode::Meta, "gfx/controls/Keyboard/Meta.png"),
    (KeyCode::Hyper, "gfx/controls/Keyboard/Hyper.png"),
    (KeyCode::Turbo, "gfx/controls/Keyboard/Turbo.png"),
    (KeyCode::Abort, "gfx/controls/Keyboard/Abort.png"),
    (KeyCode::Resume, "gfx/controls/Keyboard/Resume.png"),
    (KeyCode::Suspend, "gfx/controls/Keyboard/Suspend.png"),
    (KeyCode::Again, "gfx/controls/Keyboard/Again.png"),
    (KeyCode::Copy, "gfx/controls/Keyboard/Copy.png"),
    (KeyCode::Cut, "gfx/controls/Keyboard/Cut.png"),
    (KeyCode::Find, "gfx/controls/Keyboard/Find.png"),
    (KeyCode::Open, "gfx/controls/Keyboard/Open.png"),
    (KeyCode::Paste, "gfx/controls/Keyboard/Paste.png"),
    (KeyCode::Props, "gfx/controls/Keyboard/Props.png"),
    (KeyCode::Select, "gfx/controls/Keyboard/Select.png"),
    (KeyCode::Undo, "gfx/controls/Keyboard/Undo.png"),
    (KeyCode::Hiragana, "gfx/controls/Keyboard/Hiragana.png"),
    (KeyCode::Katakana, "gfx/controls/Keyboard/Katakana.png"),
    (KeyCode::F1, "gfx/controls/Keyboard/F1.png"),
    (KeyCode::F2, "gfx/controls/Keyboard/F2.png"),
    (KeyCode::F3, "gfx/controls/Keyboard/F3.png"),
    (KeyCode::F4, "gfx/controls/Keyboard/F4.png"),
    (KeyCode::F5, "gfx/controls/Keyboard/F5.png"),
    (KeyCode::F6, "gfx/controls/Keyboard/F6.png"),
    (KeyCode::F7, "gfx/controls/Keyboard/F7.png"),
    (KeyCode::F8, "gfx/controls/Keyboard/F8.png"),
    (KeyCode::F9, "gfx/controls/Keyboard/F9.png"),
    (KeyCode::F10, "gfx/controls/Keyboard/F10.png"),
    (KeyCode::F11, "gfx/controls/Keyboard/F11.png"),
    (KeyCode::F12, "gfx/controls/Keyboard/F12.png"),
    (KeyCode::F13, "gfx/controls/Keyboard/F13.png"),
    (KeyCode::F14, "gfx/controls/Keyboard/F14.png"),
    (KeyCode::F15, "gfx/controls/Keyboard/F15.png"),
    (KeyCode::F16, "gfx/controls/Keyboard/F16.png"),
    (KeyCode::F17, "gfx/controls/Keyboard/F17.png"),
    (KeyCode::F18, "gfx/controls/Keyboard/F18.png"),
    (KeyCode::F19, "gfx/controls/Keyboard/F19.png"),
    (KeyCode::F20, "gfx/controls/Keyboard/F20.png"),
    (KeyCode::F21, "gfx/controls/Keyboard/F21.png"),
    (KeyCode::F22, "gfx/controls/Keyboard/F22.png"),
    (KeyCode::F23, "gfx/controls/Keyboard/F23.png"),
    (KeyCode::F24, "gfx/controls/Keyboard/F24.png"),
    (KeyCode::F25, "gfx/controls/Keyboard/F25.png"),
    (KeyCode::F26, "gfx/controls/Keyboard/F26.png"),
    (KeyCode::F27, "gfx/controls/Keyboard/F27.png"),
    (KeyCode::F28, "gfx/controls/Keyboard/F28.png"),
    (KeyCode::F29, "gfx/controls/Keyboard/F29.png"),
    (KeyCode::F30, "gfx/controls/Keyboard/F30.png"),
    (KeyCode::F31, "gfx/controls/Keyboard/F31.png"),
    (KeyCode::F32, "gfx/controls/Keyboard/F32.png"),
    (KeyCode::F33, "gfx/controls/Keyboard/F33.png"),
    (KeyCode::F34, "gfx/controls/Keyboard/F34.png"),
    (KeyCode::F35, "gfx/controls/Keyboard/F35.png"),
];

#[derive(Resource)]
pub struct GameControllerAssets {
    pub xbox: HashMap<GamepadButton, Handle<Image>>,
    pub xbox_focused: HashMap<GamepadButton, Handle<Image>>,
}

const XBOX_ASSETS: &[(GamepadButton, &str)] = &[
    (GamepadButton::South, "gfx/controls/XBox/South.png"),
    (GamepadButton::East, "gfx/controls/XBox/East.png"),
    (GamepadButton::North, "gfx/controls/XBox/North.png"),
    (GamepadButton::West, "gfx/controls/XBox/West.png"),
    (
        GamepadButton::LeftTrigger,
        "gfx/controls/XBox/LeftTrigger.png",
    ),
    (
        GamepadButton::LeftTrigger2,
        "gfx/controls/XBox/LeftTrigger2.png",
    ),
    (
        GamepadButton::RightTrigger,
        "gfx/controls/XBox/RightTrigger.png",
    ),
    (
        GamepadButton::RightTrigger2,
        "gfx/controls/XBox/RightTrigger2.png",
    ),
    (GamepadButton::Select, "gfx/controls/XBox/Select.png"),
    (GamepadButton::Start, "gfx/controls/XBox/Start.png"),
    (GamepadButton::DPadUp, "gfx/controls/XBox/DPadUp.png"),
    (GamepadButton::DPadDown, "gfx/controls/XBox/DPadDown.png"),
    (GamepadButton::DPadLeft, "gfx/controls/XBox/DPadLeft.png"),
    (GamepadButton::DPadRight, "gfx/controls/XBox/DPadRight.png"),
];

const XBOX_FOCUSED_ASSETS: &[(GamepadButton, &str)] = &[
    (GamepadButton::South, "gfx/controls/XBox/Focused/South.png"),
    (GamepadButton::East, "gfx/controls/XBox/Focused/East.png"),
    (GamepadButton::North, "gfx/controls/XBox/Focused/North.png"),
    (GamepadButton::West, "gfx/controls/XBox/Focused/West.png"),
    (
        GamepadButton::DPadUp,
        "gfx/controls/XBox/Focused/DPadUp.png",
    ),
    (
        GamepadButton::DPadDown,
        "gfx/controls/XBox/Focused/DPadDown.png",
    ),
    (
        GamepadButton::DPadLeft,
        "gfx/controls/XBox/Focused/DPadLeft.png",
    ),
    (
        GamepadButton::DPadRight,
        "gfx/controls/XBox/Focused/DPadRight.png",
    ),
];

#[derive(Resource)]
pub struct TitleAssets {
    pub medium: Handle<Font>,
    pub bold: Handle<Font>,
    pub title: Handle<Image>,
    pub logo: Handle<Image>,
}

pub fn title_assets_loaded(assets: Res<TitleAssets>, server: Res<AssetServer>) -> bool {
    server.is_loaded(&assets.title)
        && server.is_loaded(&assets.logo)
        && server.is_loaded(&assets.medium)
        && server.is_loaded(&assets.bold)
}

#[derive(Resource)]
pub struct BoardAssets {
    pub tiles: Handle<Image>,
    pub layout: Handle<TextureAtlasLayout>,
    pub frame: Handle<Image>,
    pub hud_gradient: Handle<Image>,
    pub next_gradient: Handle<Image>,
}

pub fn board_assets_loaded(assets: Res<BoardAssets>, server: Res<AssetServer>) -> bool {
    server.is_loaded(&assets.tiles) && server.is_loaded(&assets.frame)
}

impl BoardAssets {
    pub fn sprite(&self, index: usize) -> Sprite {
        Sprite {
            custom_size: Some(Vec2::ONE),
            ..Sprite::from_atlas_image(
                self.tiles.clone(),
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
    mut tracker: ResMut<LoadingAssets>,
) {
    let pixel_art = |path: &'static str| -> Handle<Image> {
        assets
            .load_builder()
            .with_settings(|settings: &mut ImageLoaderSettings| {
                settings.sampler = ImageSampler::nearest();
            })
            .load(path)
    };

    commands.insert_resource(TitleAssets {
        title: tracker.track(assets.load("gfx/title.png")),
        logo: tracker.track(assets.load("gfx/logo.png")),
        medium: tracker.track(assets.load("font/HankenGrotesk-Medium.ttf")),
        bold: tracker.track(assets.load("font/HankenGrotesk-Bold.ttf")),
    });

    commands.insert_resource(BoardAssets {
        tiles: tracker.track(pixel_art("gfx/tiles.png")),
        frame: tracker.track(pixel_art("gfx/frame.png")),
        hud_gradient: images.add(gradient(fade_right)),
        next_gradient: images.add(gradient(fade_sides)),
        layout: layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(TILE_TEXELS),
            ATLAS_COLS as u32,
            ATLAS_ROWS as u32,
            None,
            None,
        )),
    });

    let backgrounds: Vec<Handle<Image>> = (0..BACKGROUND_COUNT)
        .map(|i| tracker.track(assets.load(format!("gfx/level{:03}.png", i * 100))))
        .collect();

    commands.insert_resource(Backgrounds(backgrounds));

    let keyboard: HashMap<KeyCode, Handle<Image>> = KEYBOARD_ASSETS
        .iter()
        .map(|it| (it.0, tracker.track(assets.load(it.1))))
        .collect();

    let xbox: HashMap<GamepadButton, Handle<Image>> = XBOX_ASSETS
        .iter()
        .map(|it| (it.0, tracker.track(assets.load(it.1))))
        .collect();

    let xbox_focused: HashMap<GamepadButton, Handle<Image>> = XBOX_FOCUSED_ASSETS
        .iter()
        .map(|it| (it.0, tracker.track(assets.load(it.1))))
        .collect();

    commands.insert_resource(KeyboardAssets { images: keyboard });
    commands.insert_resource(GameControllerAssets { xbox, xbox_focused });
}
