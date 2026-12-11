use bevy::core_pipeline::bloom::Bloom;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::camera::RenderTarget;
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages};
use bevy::window::PrimaryWindow;

use crate::board::KeyDirectionalLight;
use crate::state::{GameState, QualityTier, ScreenState};

pub struct NeonCameraPlugin;

impl Plugin for NeonCameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_main_camera)
            .add_systems(
                Update,
                (
                    update_camera_framing,
                    sync_quality_settings,
                    sync_low_res_target,
                ),
            );
    }
}

#[derive(Component)]
pub struct MainGameCamera;

#[derive(Resource)]
struct LowResRenderTarget {
    image: Handle<Image>,
    last_size: UVec2,
}

fn make_bloom(intensity: f32) -> Bloom {
    Bloom {
        intensity,
        low_frequency_boost: 0.6,
        high_pass_frequency: 1.0,
        ..Bloom::NATURAL
    }
}

fn spawn_main_camera(
    mut commands: Commands,
    state: Res<GameState>,
    mut images: ResMut<Assets<Image>>,
) {
    let quality = state.quality;
    let use_hdr = quality.uses_hdr();
    let tonemapping = if use_hdr {
        Tonemapping::AgX
    } else {
        Tonemapping::None
    };

    let target = if cfg!(target_os = "android") {
        let mut image = Image::new_fill(
            Extent3d {
                width: 540,
                height: 1200,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            &[4, 5, 15, 255],
            TextureFormat::bevy_default(),
            RenderAssetUsages::default(),
        );
        image.texture_descriptor.usage = TextureUsages::TEXTURE_BINDING
            | TextureUsages::COPY_DST
            | TextureUsages::RENDER_ATTACHMENT;
        image.sampler = ImageSampler::linear();
        let handle = images.add(image);

        commands.insert_resource(LowResRenderTarget {
            image: handle.clone(),
            last_size: UVec2::new(540, 1200),
        });

        // Crisp native-resolution 2D/UI compositor camera
        commands.spawn((
            Camera2d,
            Camera {
                order: 1,
                clear_color: ClearColorConfig::None,
                ..default()
            },
            Msaa::Off,
            IsDefaultUiCamera,
        ));

        // Fullscreen upscaled 3D backdrop behind UI
        commands.spawn((
            ImageNode::new(handle.clone()),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            GlobalZIndex(-100),
        ));

        RenderTarget::Image(handle)
    } else {
        RenderTarget::default()
    };

    let mut cam = commands.spawn((
        MainGameCamera,
        Camera3d::default(),
        Camera {
            order: if cfg!(target_os = "android") { -1 } else { 0 },
            target,
            hdr: use_hdr,
            clear_color: ClearColorConfig::Custom(Color::srgb(0.015, 0.02, 0.06)),
            ..default()
        },
        tonemapping,
        quality.msaa(),
        Projection::Perspective(PerspectiveProjection {
            fov: 40.0f32.to_radians(),
            near: 0.1,
            far: 160.0,
            ..default()
        }),
        Transform::from_xyz(0.0, 9.0, 9.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    if let Some(intensity) = quality.bloom_intensity() {
        cam.insert(make_bloom(intensity));
    }
}

fn update_camera_framing(
    time: Res<Time>,
    screen: Res<State<ScreenState>>,
    mut state: ResMut<GameState>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut cam_q: Query<(&mut Transform, &mut Projection), With<MainGameCamera>>,
) {
    let Ok(window) = windows.get_single() else { return };
    let Ok((mut tf, mut proj)) = cam_q.get_single_mut() else { return };

    let dt = time.delta_secs().min(0.05);
    let aspect = (window.width() / window.height().max(1.0)).max(0.35);
    let is_portrait = aspect < 0.85;

    let fov_deg: f32 = if is_portrait { 44.0 } else { 38.0 };
    if let Projection::Perspective(ref mut p) = *proj {
        p.fov = fov_deg.to_radians();
    }

    let n = state.level_cfg.grid_size as f32;
    let board_span = n * state.cell_size + 0.85;

    let v_fov = fov_deg.to_radians();
    let h_fov = 2.0 * ((v_fov * 0.5).tan() * aspect).atan();
    let needed_w = (board_span * 0.72) / (h_fov * 0.5).tan();
    let needed_h = (board_span * 0.76) / (v_fov * 0.5).tan();
    let base_dist = needed_w.max(needed_h) * if is_portrait { 1.08 } else { 1.04 };
    let elev = (if is_portrait { 0.92 } else { 0.80 } + state.camera_pitch_offset).clamp(0.35, 1.38);

    let default_yaw = if is_portrait { 0.0 } else { 0.16 };
    let lerp_factor = 1.0 - (-8.0 * dt).exp();
    state.camera_yaw += ((state.camera_target_yaw + default_yaw) - state.camera_yaw) * lerp_factor;

    let idle_yaw = if *screen.get() == ScreenState::Title {
        (state.clock_time * 0.35).sin() * 0.25
    } else {
        0.0
    };
    let yaw = state.camera_yaw + idle_yaw;

    let mut target_pos = Vec3::new(
        yaw.sin() * elev.cos() * base_dist,
        elev.sin() * base_dist,
        yaw.cos() * elev.cos() * base_dist + if is_portrait { 0.65 } else { 0.45 },
    );

    if state.shake_intensity > 0.002 {
        let s = state.shake_intensity;
        let t = state.clock_time * 97.0;
        target_pos.x += t.sin() * s;
        target_pos.y += (t * 1.37).cos() * s;
        state.shake_intensity *= 0.86f32.powf(dt * 60.0);
    } else {
        state.shake_intensity = 0.0;
    }

    tf.translation = tf.translation.lerp(target_pos, lerp_factor);
    let look_target = Vec3::new(
        0.0,
        if is_portrait { -0.15 } else { -0.05 },
        if is_portrait { 0.15 } else { 0.10 },
    );
    tf.look_at(look_target, Vec3::Y);
}

fn sync_quality_settings(
    mut commands: Commands,
    state: Res<GameState>,
    mut cam_q: Query<
        (
            Entity,
            &mut Camera,
            &mut Msaa,
            &mut Tonemapping,
            Option<&mut Bloom>,
        ),
        With<MainGameCamera>,
    >,
    mut dir_light_q: Query<&mut DirectionalLight, With<KeyDirectionalLight>>,
    mut last_tier: Local<Option<QualityTier>>,
) {
    if *last_tier == Some(state.quality) {
        return;
    }
    *last_tier = Some(state.quality);

    let quality = state.quality;
    let use_hdr = quality.uses_hdr();

    if let Ok((cam_ent, mut cam, mut msaa, mut tonemapping, bloom_opt)) = cam_q.get_single_mut() {
        *msaa = quality.msaa();
        cam.hdr = use_hdr;
        *tonemapping = if use_hdr {
            Tonemapping::AgX
        } else {
            Tonemapping::None
        };

        match quality.bloom_intensity() {
            Some(intensity) => {
                if let Some(mut bloom) = bloom_opt {
                    bloom.intensity = intensity;
                } else {
                    commands.entity(cam_ent).insert(make_bloom(intensity));
                }
            }
            None => {
                if bloom_opt.is_some() {
                    commands.entity(cam_ent).remove::<Bloom>();
                }
            }
        }
    }

    if let Ok(mut key_light) = dir_light_q.get_single_mut() {
        key_light.shadows_enabled = quality.uses_shadows();
    }
}

fn sync_low_res_target(
    state: Res<GameState>,
    windows: Query<&Window, With<PrimaryWindow>>,
    rt_opt: Option<ResMut<LowResRenderTarget>>,
    mut images: ResMut<Assets<Image>>,
) {
    let Some(mut rt) = rt_opt else { return };
    let Ok(window) = windows.get_single() else { return };
    let pw = window.physical_width();
    let ph = window.physical_height();
    if pw == 0 || ph == 0 {
        return;
    }

    let scale = state.quality.render_scale();
    let target_w = ((pw as f32 * scale).round() as u32).max(160);
    let target_h = ((ph as f32 * scale).round() as u32).max(160);
    let desired = UVec2::new(target_w, target_h);

    if rt.last_size == desired {
        return;
    }
    rt.last_size = desired;

    if let Some(image) = images.get_mut(&rt.image) {
        image.resize(Extent3d {
            width: target_w,
            height: target_h,
            depth_or_array_layers: 1,
        });
    }
}
