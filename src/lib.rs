pub mod audio;
pub mod board;
pub mod camera;
pub mod cutscene;
pub mod gameplay;
pub mod levels;
pub mod materials;
pub mod save;
pub mod state;
pub mod story;
pub mod ui;
pub mod ui_glass;
pub mod vfx;

use bevy::asset::AssetMetaCheck;
use bevy::prelude::*;
use bevy::window::{PresentMode, WindowMode};

use crate::audio::NeonAudioPlugin;
use crate::board::NeonBoardPlugin;
use crate::camera::NeonCameraPlugin;
use crate::cutscene::NeonCutscenePlugin;
use crate::gameplay::NeonGameplayPlugin;
use crate::materials::NeonMaterialsPlugin;
use crate::save::load_progress;
use crate::state::{
    CalloutEvent, GameActionEvent, GameAssets, GameState, LoadLevelEvent, ScreenState, SfxEvent,
    SpawnShatterEvent, SpawnSparksEvent, SpawnVictoryBurstEvent,
};
use crate::story::CUTSCENE_IMAGE_PATHS;
use crate::ui::NeonUiPlugin;
use crate::vfx::NeonVfxPlugin;

#[cfg(target_os = "android")]
#[bevy_main]
fn main() {
    run_app();
}

pub fn run_app() {
    #[cfg(target_arch = "wasm32")]
    console_error_panic_hook::set_once();

    let saved = load_progress();

    let mut app = App::new();

    app.add_plugins(
        DefaultPlugins
            .set(AssetPlugin {
                // Prevents 404 .meta requests on static Web hosts & Android APK assets
                meta_check: AssetMetaCheck::Never,
                ..default()
            })
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Neon Shape: Block Puzzle 3D".into(),
                    canvas: Some("#bevy-canvas".into()),
                    fit_canvas_to_parent: true,
                    prevent_default_event_handling: true,
                    present_mode: PresentMode::AutoVsync,
                    #[cfg(target_os = "android")]
                    mode: WindowMode::BorderlessFullscreen(MonitorSelection::Current),
                    #[cfg(not(target_os = "android"))]
                    mode: WindowMode::Windowed,
                    ..default()
                }),
                ..default()
            }),
    )
    .init_state::<ScreenState>()
    .insert_resource(GameState::new(saved))
    .add_event::<LoadLevelEvent>()
    .add_event::<CalloutEvent>()
    .add_event::<SfxEvent>()
    .add_event::<SpawnShatterEvent>()
    .add_event::<SpawnSparksEvent>()
    .add_event::<SpawnVictoryBurstEvent>()
    .add_event::<GameActionEvent>()
    .add_systems(PreStartup, load_game_assets)
    .add_plugins((
        NeonMaterialsPlugin,
        NeonCameraPlugin,
        NeonBoardPlugin,
        NeonVfxPlugin,
        NeonAudioPlugin,
        NeonCutscenePlugin,
        NeonGameplayPlugin,
        NeonUiPlugin,
    ));

    app.run();
}

fn load_game_assets(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(GameAssets {
        crystal_scene: asset_server
            .load(GltfAssetLabel::Scene(0).from_asset("models/crystal_block.glb")),
        emitter_scene: asset_server
            .load(GltfAssetLabel::Scene(0).from_asset("models/laser_emitter.glb")),
        corner_scene: asset_server
            .load(GltfAssetLabel::Scene(0).from_asset("models/board_corner_pylon.glb")),
        star_scene: asset_server
            .load(GltfAssetLabel::Scene(0).from_asset("models/victory_star.glb")),
        sfx_tick: asset_server.load("audio/tick.mp3"),
        sfx_place: asset_server.load("audio/place.mp3"),
        sfx_shatter: asset_server.load("audio/shatter.mp3"),
        sfx_laser: asset_server.load("audio/laser.mp3"),
        sfx_victory: asset_server.load("audio/victory.mp3"),
        ui_title_logo: asset_server.load("ui/title_logo.webp"),
        cutscene_images: CUTSCENE_IMAGE_PATHS
            .iter()
            .map(|p| asset_server.load(*p))
            .collect(),
    });
}
