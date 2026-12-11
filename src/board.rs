use bevy::pbr::{CascadeShadowConfigBuilder, DirectionalLightShadowMap};
use bevy::prelude::*;
use std::collections::HashMap;
use std::f32::consts::FRAC_PI_2;

use crate::levels::edge_key;
use crate::materials::{
    CosmicFloorMaterial, CosmicFloorUniforms, CosmicSkyMaterial, CosmicSkyUniforms,
    HoloBoardMaterial, HoloBoardUniforms, HoloGhostMaterial, HoloGhostUniforms,
    LaserWallMaterial, LaserWallUniforms, PlasmaRibbonMaterial, PlasmaRibbonUniforms,
};
use crate::state::{
    hex_to_color, hex_to_linear_vec4, GameAssets, GameState, LoadLevelEvent, BIOME_THEMES,
    NEON_PALETTE,
};

pub struct NeonBoardPlugin;

impl Plugin for NeonBoardPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(DirectionalLightShadowMap { size: 1024 })
            .init_resource::<SceneHandles>()
            .add_systems(Startup, setup_environment_and_lights)
            .add_systems(Update, (animate_floating_polys, handle_load_level_board));
    }
}

#[derive(Component)]
pub struct KeyDirectionalLight;

#[derive(Resource, Default)]
pub struct SceneHandles {
    pub sky_mat: Handle<CosmicSkyMaterial>,
    pub floor_mat: Handle<CosmicFloorMaterial>,
    pub holo_board_mat: Option<Handle<HoloBoardMaterial>>,
    pub ribbon_entity: Option<Entity>,
    pub ribbon_mesh: Handle<Mesh>,
    pub ribbon_mat: Handle<PlasmaRibbonMaterial>,
    pub cursor_light: Option<Entity>,
    pub laser_lights: Vec<Entity>,
    pub laser_positions: Vec<Vec3>,
    pub piece_rim_mat: Handle<StandardMaterial>,
    pub piece_core_mats: Vec<Handle<StandardMaterial>>,
    pub piece_cell_size: f32,
    pub piece_outer_mesh: Handle<Mesh>,
    pub piece_core_mesh: Handle<Mesh>,
    pub piece_base_mesh: Handle<Mesh>,
}

#[derive(Component)]
pub struct LevelEntity;

#[derive(Component)]
pub struct PieceEntity(pub u32);

#[derive(Component)]
pub struct PreviewEntity;

#[derive(Component)]
pub struct HintEntity;

#[derive(Component)]
pub struct VictoryStarEntity {
    pub index: usize,
    pub base_y: f32,
}

#[derive(Component)]
struct FloatingPolyomino {
    base_pos: Vec3,
    speed: f32,
    phase: f32,
    rot_speed: Vec3,
}

#[allow(clippy::too_many_arguments)]
fn setup_environment_and_lights(
    mut commands: Commands,
    state: Res<GameState>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut std_mats: ResMut<Assets<StandardMaterial>>,
    mut sky_mats: ResMut<Assets<CosmicSkyMaterial>>,
    mut floor_mats: ResMut<Assets<CosmicFloorMaterial>>,
    mut ribbon_mats: ResMut<Assets<PlasmaRibbonMaterial>>,
    mut ghost_mats: ResMut<Assets<HoloGhostMaterial>>,
    mut handles: ResMut<SceneHandles>,
    mut load_writer: EventWriter<LoadLevelEvent>,
) {
    // Cache shared crystal piece materials once across all levels & pieces
    handles.piece_rim_mat = std_mats.add(StandardMaterial {
        base_color: hex_to_color(0x161d36),
        metallic: 0.85,
        perceptual_roughness: 0.25,
        ..default()
    });
    handles.piece_core_mats = NEON_PALETTE
        .iter()
        .map(|pal| {
            let lin_hex = LinearRgba::from(hex_to_color(pal.hex));
            std_mats.add(StandardMaterial {
                base_color: hex_to_color(pal.core),
                emissive: LinearRgba::new(
                    lin_hex.red * 3.0,
                    lin_hex.green * 3.0,
                    lin_hex.blue * 3.0,
                    1.0,
                ),
                perceptual_roughness: 0.15,
                metallic: 0.1,
                ..default()
            })
        })
        .collect();

    // Ambient & Key + Rim Lighting Stack
    commands.insert_resource(AmbientLight {
        color: hex_to_color(0x5288cc),
        brightness: 420.0,
    });

    commands.spawn((
        KeyDirectionalLight,
        DirectionalLight {
            color: hex_to_color(0xeef6ff),
            illuminance: 14_000.0,
            shadows_enabled: state.quality.uses_shadows(),
            ..default()
        },
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            maximum_distance: 28.0,
            ..default()
        }
        .build(),
        Transform::from_xyz(7.0, 14.0, 8.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    commands.spawn((
        DirectionalLight {
            color: hex_to_color(0xc04dff),
            illuminance: 4_500.0,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(-9.0, 6.0, -10.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Dynamic Cursor VPL Light
    let cursor_light = commands
        .spawn((
            PointLight {
                color: hex_to_color(0x00f2ff),
                intensity: 0.0,
                range: 6.0,
                shadows_enabled: false,
                ..default()
            },
            Transform::from_xyz(0.0, 0.65, 0.0),
        ))
        .id();
    handles.cursor_light = Some(cursor_light);

    // Pooled Golden Laser VPL PointLights (4)
    for _ in 0..4 {
        let pl = commands
            .spawn((
                PointLight {
                    color: hex_to_color(0xffb429),
                    intensity: 0.0,
                    range: 6.5,
                    shadows_enabled: false,
                    ..default()
                },
                Transform::from_xyz(0.0, -10.0, 0.0),
            ))
            .id();
        handles.laser_lights.push(pl);
    }

    // Cosmic Sky Dome (inverted scale so interior faces camera)
    let biome = BIOME_THEMES[0];
    let sky_mat = sky_mats.add(CosmicSkyMaterial {
        uniforms: CosmicSkyUniforms {
            top_color: hex_to_linear_vec4(biome.bg_top, 1.0),
            mid_color: hex_to_linear_vec4(biome.bg_mid, 1.0),
            glow_color: hex_to_linear_vec4(biome.bg_glow, 1.0),
            accent_color: hex_to_linear_vec4(biome.grid_a, 1.0),
            params: Vec4::ZERO,
        },
    });
    handles.sky_mat = sky_mat.clone();
    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(72.0).mesh().uv(16, 12))),
        MeshMaterial3d(sky_mat),
        Transform::from_scale(Vec3::splat(-1.0)),
    ));

    // Infinite Synthwave Perspective Floor
    let floor_mat = floor_mats.add(CosmicFloorMaterial {
        uniforms: CosmicFloorUniforms {
            color_a: hex_to_linear_vec4(biome.grid_a, 1.0),
            color_b: hex_to_linear_vec4(biome.grid_b, 1.0),
            bg_color: hex_to_linear_vec4(0x050716, 1.0),
            params: Vec4::ZERO,
        },
    });
    handles.floor_mat = floor_mat.clone();
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(110.0, 110.0))),
        MeshMaterial3d(floor_mat),
        Transform::from_xyz(0.0, -2.8, 0.0),
    ));

    // Plasma Drawing Ribbon Entity (initially hidden)
    let ribbon_mat = ribbon_mats.add(PlasmaRibbonMaterial {
        uniforms: PlasmaRibbonUniforms {
            color: hex_to_linear_vec4(0x00f2ff, 1.0),
            params: Vec4::ZERO,
        },
    });
    let mut init_ribbon = Mesh::new(
        bevy::render::mesh::PrimitiveTopology::TriangleList,
        bevy::render::render_asset::RenderAssetUsages::MAIN_WORLD
            | bevy::render::render_asset::RenderAssetUsages::RENDER_WORLD,
    );
    init_ribbon.insert_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0_f32; 3]; 3]);
    init_ribbon.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0_f32, 1.0, 0.0]; 3]);
    init_ribbon.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0_f32; 2]; 3]);
    init_ribbon.insert_indices(bevy::render::mesh::Indices::U32(vec![0, 1, 2]));
    let ribbon_mesh = meshes.add(init_ribbon);
    let ribbon_ent = commands
        .spawn((
            Mesh3d(ribbon_mesh.clone()),
            MeshMaterial3d(ribbon_mat.clone()),
            Transform::default(),
            Visibility::Hidden,
        ))
        .id();
    handles.ribbon_entity = Some(ribbon_ent);
    handles.ribbon_mesh = ribbon_mesh;
    handles.ribbon_mat = ribbon_mat;

    // Background Floating Holographic Polyominoes
    let shapes: &[&[(i32, i32)]] = &[
        &[(0, 0), (1, 0), (2, 0), (2, 1)],
        &[(0, 0), (0, 1), (0, 2), (1, 1)],
        &[(0, 1), (1, 0), (1, 1), (1, 2), (2, 1)],
        &[(0, 0), (0, 1), (1, 0), (1, 1)],
        &[(0, 0), (0, 1), (1, 1), (1, 2)],
        &[(0, 0), (1, 0), (1, 1)],
    ];
    let positions = [
        Vec3::new(-8.5, 2.2, -5.5),
        Vec3::new(8.8, 2.8, -5.2),
        Vec3::new(-9.2, -0.4, 2.4),
        Vec3::new(9.0, 0.2, 2.8),
        Vec3::new(-6.2, 3.8, -9.0),
        Vec3::new(6.6, 3.4, -8.5),
    ];

    let cube_mesh = meshes.add(Cuboid::new(0.58, 0.58, 0.58));
    for (idx, cells) in shapes.iter().enumerate() {
        let pal = NEON_PALETTE[idx % NEON_PALETTE.len()];
        let mat = ghost_mats.add(HoloGhostMaterial {
            uniforms: HoloGhostUniforms {
                color: hex_to_linear_vec4(pal.hex, 1.0),
                params: Vec4::new(0.0, 0.55, 0.0, 0.0),
            },
        });
        let base_pos = positions[idx];
        commands
            .spawn((
                Transform::from_translation(base_pos),
                Visibility::Visible,
                FloatingPolyomino {
                    base_pos,
                    speed: 0.5 + (idx % 3) as f32 * 0.22,
                    phase: idx as f32 * 1.3,
                    rot_speed: Vec3::new(0.22, 0.35 + idx as f32 * 0.05, 0.14),
                },
            ))
            .with_children(|parent| {
                for &(r, c) in *cells {
                    parent.spawn((
                        Mesh3d(cube_mesh.clone()),
                        MeshMaterial3d(mat.clone()),
                        Transform::from_xyz((c - 1) as f32 * 0.62, (r - 1) as f32 * 0.62, 0.0),
                    ));
                }
            });
    }

    // Boot directly onto Level 1 Title showcase!
    load_writer.send(LoadLevelEvent {
        level: 1,
        title_demo: true,
    });
}

fn animate_floating_polys(
    time: Res<Time>,
    state: Res<GameState>,
    mut query: Query<(&mut Transform, &FloatingPolyomino)>,
) {
    let dt = time.delta_secs().min(0.05);
    let t = state.clock_time;
    for (mut tf, fp) in &mut query {
        tf.translation.y = fp.base_pos.y + (t * fp.speed + fp.phase).sin() * 0.55;
        let dq = Quat::from_euler(
            EulerRot::XYZ,
            fp.rot_speed.x * dt,
            fp.rot_speed.y * dt,
            fp.rot_speed.z * dt,
        );
        tf.rotation = (dq * tf.rotation).normalize();
    }
}

#[allow(clippy::too_many_arguments)]
fn handle_load_level_board(
    mut commands: Commands,
    mut events: EventReader<LoadLevelEvent>,
    mut state: ResMut<GameState>,
    mut handles: ResMut<SceneHandles>,
    assets: Res<GameAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut std_mats: ResMut<Assets<StandardMaterial>>,
    mut board_mats: ResMut<Assets<HoloBoardMaterial>>,
    mut laser_mats: ResMut<Assets<LaserWallMaterial>>,
    mut sky_mats: ResMut<Assets<CosmicSkyMaterial>>,
    mut floor_mats: ResMut<Assets<CosmicFloorMaterial>>,
    level_entities: Query<Entity, With<LevelEntity>>,
    mut lights: Query<(&mut PointLight, &mut Transform)>,
    mut ribbon_vis: Query<&mut Visibility>,
) {
    let Some(ev) = events.read().last() else { return };

    // Despawn previous level geometry, lasers, pieces, hints, stars
    for ent in &level_entities {
        commands.entity(ent).despawn_recursive();
    }

    let cfg = state.level_cache.get(ev.level);
    let n = cfg.grid_size;
    let cell_size = if n <= 5 {
        1.04
    } else if n == 6 {
        0.92
    } else {
        0.82
    };

    state.level_cfg = cfg.clone();
    state.cell_size = cell_size;
    if (handles.piece_cell_size - cell_size).abs() > 1e-4 {
        handles.piece_cell_size = cell_size;
        handles.piece_outer_mesh =
            meshes.add(Cuboid::new(cell_size * 0.88, 0.48, cell_size * 0.88));
        handles.piece_core_mesh =
            meshes.add(Cuboid::new(cell_size * 0.52, 0.28, cell_size * 0.52));
        handles.piece_base_mesh =
            meshes.add(Cuboid::new(cell_size * 0.92, 0.08, cell_size * 0.92));
    }
    state.placed_pieces.clear();
    state.occupied_by = vec![vec![-1; n]; n];
    state.traced_cells.clear();
    state.traced_set.clear();
    state.ribbon_points.clear();
    state.is_drawing = false;
    state.orbit_active = false;
    state.orbit_last_pos = None;
    state.smash_mode = false;
    state.smash_charges = 3;
    state.hint_charges = 5;
    state.level_elapsed = 0.0;
    state.combo_count = 0;
    state.ai_used_in_level = false;
    state.ai_current_piece_cells.clear();
    state.ai_trace_index = 0;
    state.ui_dirty = true;

    state.laser_set.clear();
    for w in &cfg.laser_walls {
        state.laser_set.insert(edge_key(w.r1, w.c1, w.r2, w.c2));
    }

    if let Some(re) = handles.ribbon_entity {
        if let Ok(mut vis) = ribbon_vis.get_mut(re) {
            *vis = Visibility::Hidden;
        }
    }

    // Apply biome theme to Cosmic Sky & Floor
    let biome = BIOME_THEMES[cfg.biome_index % BIOME_THEMES.len()];
    if let Some(sky) = sky_mats.get_mut(&handles.sky_mat) {
        sky.uniforms.top_color = hex_to_linear_vec4(biome.bg_top, 1.0);
        sky.uniforms.mid_color = hex_to_linear_vec4(biome.bg_mid, 1.0);
        sky.uniforms.glow_color = hex_to_linear_vec4(biome.bg_glow, 1.0);
        sky.uniforms.accent_color = hex_to_linear_vec4(biome.grid_a, 1.0);
    }
    if let Some(floor) = floor_mats.get_mut(&handles.floor_mat) {
        floor.uniforms.color_a = hex_to_linear_vec4(biome.grid_a, 1.0);
        floor.uniforms.color_b = hex_to_linear_vec4(biome.grid_b, 1.0);
    }

    // 1. Holographic Glass Grid Plane
    let grid_span = n as f32 * cell_size;
    let holo_mat = board_mats.add(HoloBoardMaterial {
        uniforms: HoloBoardUniforms {
            grid_color: hex_to_linear_vec4(biome.grid_a, 1.0),
            accent_color: hex_to_linear_vec4(biome.grid_b, 1.0),
            shock_color: hex_to_linear_vec4(0x00f0ff, 1.0),
            cursor_and_shock: Vec4::new(-10.0, -10.0, 0.5, 0.5),
            params: Vec4::new(state.clock_time, n as f32, 0.0, 10.0),
        },
    });
    handles.holo_board_mat = Some(holo_mat.clone());

    commands.spawn((
        LevelEntity,
        Mesh3d(meshes.add(Plane3d::default().mesh().size(grid_span, grid_span))),
        MeshMaterial3d(holo_mat),
        Transform::from_xyz(0.0, 0.01, 0.0),
    ));

    // 2. Sculpted Obsidian-Titanium Chassis Slab + Sub-chassis
    let outer_span = grid_span + 0.62;
    let armor_mat = std_mats.add(StandardMaterial {
        base_color: hex_to_color(0x11162a),
        perceptual_roughness: 0.28,
        metallic: 0.82,
        ..default()
    });
    commands.spawn((
        LevelEntity,
        Mesh3d(meshes.add(Cuboid::new(outer_span, 0.36, outer_span))),
        MeshMaterial3d(armor_mat.clone()),
        Transform::from_xyz(0.0, -0.19, 0.0),
    ));
    commands.spawn((
        LevelEntity,
        Mesh3d(meshes.add(Cuboid::new(outer_span * 0.88, 0.16, outer_span * 0.88))),
        MeshMaterial3d(armor_mat),
        Transform::from_xyz(0.0, -0.44, 0.0),
    ));

    // 3. Glowing Perimeter Neon Trim Rails
    let lin_a = LinearRgba::from(hex_to_color(biome.grid_a));
    let lin_b = LinearRgba::from(hex_to_color(biome.grid_b));
    let rail_mat_a = std_mats.add(StandardMaterial {
        base_color: hex_to_color(biome.grid_a),
        emissive: LinearRgba::new(lin_a.red * 3.0, lin_a.green * 3.0, lin_a.blue * 3.0, 1.0),
        perceptual_roughness: 0.15,
        ..default()
    });
    let rail_mat_b = std_mats.add(StandardMaterial {
        base_color: hex_to_color(biome.grid_b),
        emissive: LinearRgba::new(lin_b.red * 2.6, lin_b.green * 2.6, lin_b.blue * 2.6, 1.0),
        perceptual_roughness: 0.15,
        ..default()
    });

    let half_out = outer_span * 0.5;
    let rail_len = outer_span - 0.5;
    let rail_configs = [
        (Vec3::new(0.0, -0.06, half_out + 0.01), Vec3::new(rail_len, 0.07, 0.06), rail_mat_a.clone()),
        (Vec3::new(0.0, -0.06, -half_out - 0.01), Vec3::new(rail_len, 0.07, 0.06), rail_mat_a),
        (Vec3::new(half_out + 0.01, -0.06, 0.0), Vec3::new(0.06, 0.07, rail_len), rail_mat_b.clone()),
        (Vec3::new(-half_out - 0.01, -0.06, 0.0), Vec3::new(0.06, 0.07, rail_len), rail_mat_b),
    ];
    for (pos, size, mat) in rail_configs {
        commands.spawn((
            LevelEntity,
            Mesh3d(meshes.add(Cuboid::new(size.x, size.y, size.z))),
            MeshMaterial3d(mat),
            Transform::from_translation(pos),
        ));
    }

    // 4. Mount 4 Blender `board_corner_pylon.glb` Corner Armor Modules
    let corner_offset = half_out - 0.18;
    let corners = [
        (corner_offset, corner_offset, FRAC_PI_2),
        (-corner_offset, corner_offset, 0.0),
        (-corner_offset, -corner_offset, -FRAC_PI_2),
        (corner_offset, -corner_offset, std::f32::consts::PI),
    ];
    for (x, z, rot_y) in corners {
        commands.spawn((
            LevelEntity,
            SceneRoot(assets.corner_scene.clone()),
            Transform::from_xyz(x, -0.14, z)
                .with_rotation(Quat::from_rotation_y(rot_y))
                .with_scale(Vec3::splat(0.85)),
        ));
    }

    // 5. Build Volumetric Golden Plasma Laser Walls + Blender `laser_emitter.glb` Pylons
    let half = grid_span * 0.5;
    let mut emitter_vertices: HashMap<(i32, i32), Vec3> = HashMap::new();
    let mut wall_centers: Vec<Vec3> = Vec::new();

    let wall_h = 0.62;
    let wall_len = cell_size * 0.96;
    let wall_mesh = meshes.add(Rectangle::new(wall_len, wall_h));
    let glow_strip_mesh = meshes.add(Plane3d::default().mesh().size(wall_len, 0.22));
    let glow_strip_mat = std_mats.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.67, 0.13, 0.45),
        emissive: LinearRgba::new(2.5, 1.4, 0.2, 1.0),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        ..default()
    });

    let shared_laser_mat = if cfg.laser_walls.is_empty() {
        None
    } else {
        Some(laser_mats.add(LaserWallMaterial {
            uniforms: LaserWallUniforms {
                color_core: hex_to_linear_vec4(0xfff4b8, 1.0),
                color_mid: hex_to_linear_vec4(0xffa414, 1.0),
                color_outer: hex_to_linear_vec4(0xff4200, 1.0),
                params: Vec4::new(state.clock_time, 0.0, 0.0, 0.0),
            },
        }))
    };

    for w in &cfg.laser_walls {
        let is_horizontal = w.r1 != w.r2;
        let (cx, cz, va, vb) = if is_horizontal {
            let boundary_row = w.r1.max(w.r2) as f32;
            let cz = -half + boundary_row * cell_size;
            let cx = -half + (w.c1 as f32 + 0.5) * cell_size;
            (
                cx,
                cz,
                Vec3::new(cx - cell_size * 0.5, 0.01, cz),
                Vec3::new(cx + cell_size * 0.5, 0.01, cz),
            )
        } else {
            let boundary_col = w.c1.max(w.c2) as f32;
            let cx = -half + boundary_col * cell_size;
            let cz = -half + (w.r1 as f32 + 0.5) * cell_size;
            (
                cx,
                cz,
                Vec3::new(cx, 0.01, cz - cell_size * 0.5),
                Vec3::new(cx, 0.01, cz + cell_size * 0.5),
            )
        };

        let ka = ((va.x * 100.0).round() as i32, (va.z * 100.0).round() as i32);
        let kb = ((vb.x * 100.0).round() as i32, (vb.z * 100.0).round() as i32);
        emitter_vertices.insert(ka, va);
        emitter_vertices.insert(kb, vb);
        wall_centers.push(Vec3::new(cx, 0.34, cz));

        let lmat = shared_laser_mat.as_ref().unwrap().clone();

        let rot = if is_horizontal {
            Quat::IDENTITY
        } else {
            Quat::from_rotation_y(FRAC_PI_2)
        };
        // Double-sided pair so plasma curtain is visible from every orbit angle
        commands.spawn((
            LevelEntity,
            Mesh3d(wall_mesh.clone()),
            MeshMaterial3d(lmat.clone()),
            Transform::from_xyz(cx, wall_h * 0.5 + 0.02, cz).with_rotation(rot),
        ));
        commands.spawn((
            LevelEntity,
            Mesh3d(wall_mesh.clone()),
            MeshMaterial3d(lmat),
            Transform::from_xyz(cx, wall_h * 0.5 + 0.02, cz)
                .with_rotation(rot * Quat::from_rotation_y(std::f32::consts::PI)),
        ));

        commands.spawn((
            LevelEntity,
            Mesh3d(glow_strip_mesh.clone()),
            MeshMaterial3d(glow_strip_mat.clone()),
            Transform::from_xyz(cx, 0.025, cz).with_rotation(rot),
        ));
    }

    for (_, pos) in emitter_vertices {
        commands.spawn((
            LevelEntity,
            SceneRoot(assets.emitter_scene.clone()),
            Transform::from_translation(pos).with_scale(Vec3::splat(cell_size * 0.95)),
        ));
    }

    // Assign pooled golden GI VPL PointLights
    handles.laser_positions = wall_centers.clone();
    for (idx, &light_ent) in handles.laser_lights.iter().enumerate() {
        if let Ok((mut pl, mut tf)) = lights.get_mut(light_ent) {
            if !wall_centers.is_empty() {
                let step = (wall_centers.len() / handles.laser_lights.len()).max(1);
                if idx * step < wall_centers.len() {
                    let c = wall_centers[idx * step];
                    tf.translation = Vec3::new(c.x, 0.52, c.z);
                    pl.intensity = 12_000.0;
                    continue;
                }
            }
            tf.translation = Vec3::new(0.0, -10.0, 0.0);
            pl.intensity = 0.0;
        }
    }
}
