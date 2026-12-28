use crate::{graphics::assets::title_assets_loaded, state::ClientState, ui::*};
use bevy::{
    asset::{LoadState, UntypedAssetId},
    prelude::*,
};

#[derive(Resource, Debug, Default)]
pub struct LoadingAssets(Vec<UntypedAssetId>);

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, spawn_indicator)
        .add_systems(Update, check_loading)
        .add_systems(
            Update,
            enter_title
                .run_if(in_state(ClientState::InitialLoading))
                .run_if(title_assets_loaded),
        );
}

fn enter_title(mut next_state: ResMut<NextState<ClientState>>) {
    next_state.set(ClientState::Title);
}

impl LoadingAssets {
    pub fn track<A: Asset>(&mut self, handle: Handle<A>) -> Handle<A> {
        self.0.push((&handle).into());
        handle
    }
}

#[derive(Component)]
struct LoadingIndicator;

fn spawn_indicator(mut commands: Commands) {
    commands.spawn((
        LoadingIndicator,
        text("loading..."),
        padding(10.),
        background::color(colors::BLACK.with_alpha(0.5)),
        border::rounded(10.),
        font::color(colors::WHITE),
        Node {
            position_type: PositionType::Absolute,
            bottom: px(16),
            right: px(16),
            ..default()
        },
        Visibility::Hidden,
    ));
}

fn check_loading(
    assets: Res<LoadingAssets>,
    server: Res<AssetServer>,
    mut indicator: Single<(&mut Text, &mut Visibility), With<LoadingIndicator>>,
) {
    let mut loaded = 0;

    for id in &assets.0 {
        match server.load_state(*id) {
            LoadState::Loaded => loaded += 1,
            LoadState::Failed(err) => {
                indicator.0.0 = format!("loading failed: {err}");
                indicator.1.set_if_neq(Visibility::Inherited);
                return;
            }
            _ => {}
        }
    }

    indicator.0.0 = format!("loading... {loaded}/{}", assets.0.len());

    if loaded == assets.0.len() {
        indicator.1.set_if_neq(Visibility::Hidden);
    } else {
        indicator.1.set_if_neq(Visibility::Inherited);
    }
}
