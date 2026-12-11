#![allow(dead_code)]
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderRef, ShaderType};

use crate::state::GameState;

pub struct NeonMaterialsPlugin;

impl Plugin for NeonMaterialsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            MaterialPlugin::<CrystalShellMaterial>::default(),
            MaterialPlugin::<LaserWallMaterial>::default(),
            MaterialPlugin::<HoloBoardMaterial>::default(),
            MaterialPlugin::<PlasmaRibbonMaterial>::default(),
            MaterialPlugin::<CosmicFloorMaterial>::default(),
            MaterialPlugin::<CosmicSkyMaterial>::default(),
            MaterialPlugin::<HoloGhostMaterial>::default(),
        ))
        .add_systems(Update, update_material_uniforms);
    }
}

// 1. Crystal Shell Material
#[derive(Clone, Copy, ShaderType, Debug)]
pub struct CrystalUniforms {
    pub color: Vec4,
    pub core_color: Vec4,
    pub light_dir_time: Vec4,
    pub laser_pos_intensity: Vec4,
    pub laser_color: Vec4,
    pub fx_params: Vec4, // x=slam_flash, y=hover, z=smash_target
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct CrystalShellMaterial {
    #[uniform(0)]
    pub uniforms: CrystalUniforms,
}

impl Material for CrystalShellMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/crystal_shell.wgsl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
}

// 2. Volumetric Golden Plasma Laser Wall Material
#[derive(Clone, Copy, ShaderType, Debug)]
pub struct LaserWallUniforms {
    pub color_core: Vec4,
    pub color_mid: Vec4,
    pub color_outer: Vec4,
    pub params: Vec4, // x=time, y=pulse
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct LaserWallMaterial {
    #[uniform(0)]
    pub uniforms: LaserWallUniforms,
}

impl Material for LaserWallMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/laser_wall.wgsl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Add
    }
}

// 3. Holographic Obsidian Grid Board Material
#[derive(Clone, Copy, ShaderType, Debug)]
pub struct HoloBoardUniforms {
    pub grid_color: Vec4,
    pub accent_color: Vec4,
    pub shock_color: Vec4,
    pub cursor_and_shock: Vec4, // xy=cursor_uv, zw=shock_center
    pub params: Vec4,           // x=time, y=grid_size, z=cursor_active, w=shock_time
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct HoloBoardMaterial {
    #[uniform(0)]
    pub uniforms: HoloBoardUniforms,
}

impl Material for HoloBoardMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/holo_board.wgsl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Opaque
    }
}

// 4. Volumetric Plasma Drawing Ribbon Material
#[derive(Clone, Copy, ShaderType, Debug)]
pub struct PlasmaRibbonUniforms {
    pub color: Vec4,
    pub params: Vec4, // x=time, y=valid
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct PlasmaRibbonMaterial {
    #[uniform(0)]
    pub uniforms: PlasmaRibbonUniforms,
}

impl Material for PlasmaRibbonMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/plasma_ribbon.wgsl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Add
    }
}

// 5. Cosmic Synthwave Floor Material
#[derive(Clone, Copy, ShaderType, Debug)]
pub struct CosmicFloorUniforms {
    pub color_a: Vec4,
    pub color_b: Vec4,
    pub bg_color: Vec4,
    pub params: Vec4, // x=time
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct CosmicFloorMaterial {
    #[uniform(0)]
    pub uniforms: CosmicFloorUniforms,
}

impl Material for CosmicFloorMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/cosmic_floor.wgsl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
}

// 6. Cosmic Nebula & Starfield Sky Dome Material
#[derive(Clone, Copy, ShaderType, Debug)]
pub struct CosmicSkyUniforms {
    pub top_color: Vec4,
    pub mid_color: Vec4,
    pub glow_color: Vec4,
    pub accent_color: Vec4,
    pub params: Vec4, // x=time
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct CosmicSkyMaterial {
    #[uniform(0)]
    pub uniforms: CosmicSkyUniforms,
}

impl Material for CosmicSkyMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/cosmic_sky.wgsl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Opaque
    }
}

// 7. Holographic Hint & Selection Ghost Material
#[derive(Clone, Copy, ShaderType, Debug)]
pub struct HoloGhostUniforms {
    pub color: Vec4,
    pub params: Vec4, // x=time, y=opacity
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct HoloGhostMaterial {
    #[uniform(0)]
    pub uniforms: HoloGhostUniforms,
}

impl Material for HoloGhostMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/holo_ghost.wgsl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Add
    }
}

#[allow(clippy::too_many_arguments)]
fn update_material_uniforms(
    time: Res<Time>,
    state: Res<GameState>,
    mut crystal_mats: ResMut<Assets<CrystalShellMaterial>>,
    mut laser_mats: ResMut<Assets<LaserWallMaterial>>,
    mut board_mats: ResMut<Assets<HoloBoardMaterial>>,
    mut ribbon_mats: ResMut<Assets<PlasmaRibbonMaterial>>,
    mut floor_mats: ResMut<Assets<CosmicFloorMaterial>>,
    mut sky_mats: ResMut<Assets<CosmicSkyMaterial>>,
    mut ghost_mats: ResMut<Assets<HoloGhostMaterial>>,
) {
    let t = state.clock_time;
    let dt = time.delta_secs().min(0.05);

    for (_, m) in crystal_mats.iter_mut() {
        m.uniforms.light_dir_time.w = t;
        if m.uniforms.fx_params.x > 0.005 {
            m.uniforms.fx_params.x = (m.uniforms.fx_params.x - dt * 3.5).max(0.0);
        }
    }

    for (_, m) in laser_mats.iter_mut() {
        m.uniforms.params.x = t;
        if m.uniforms.params.y > 0.005 {
            m.uniforms.params.y *= 0.90f32.powf(dt * 60.0);
        } else {
            m.uniforms.params.y = 0.0;
        }
    }

    for (_, m) in board_mats.iter_mut() {
        m.uniforms.params.x = t;
        m.uniforms.params.w += dt;
    }

    for (_, m) in ribbon_mats.iter_mut() {
        m.uniforms.params.x = t;
    }

    for (_, m) in floor_mats.iter_mut() {
        m.uniforms.params.x = t;
    }

    for (_, m) in sky_mats.iter_mut() {
        m.uniforms.params.x = t;
    }

    for (_, m) in ghost_mats.iter_mut() {
        m.uniforms.params.x = t;
    }
}
