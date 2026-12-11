use bevy::prelude::*;
use std::collections::HashMap;
use std::f32::consts::TAU;

use crate::state::{
    hex_to_color, GameState, SpawnShatterEvent, SpawnSparksEvent, SpawnVictoryBurstEvent,
};

pub struct NeonVfxPlugin;

impl Plugin for NeonVfxPlugin {
    fn build(&self, app: &mut App) {
        let fixed_hz = if cfg!(target_os = "android") { 60.0 } else { 120.0 };
        app.insert_resource(Time::<Fixed>::from_hz(fixed_hz))
            .init_resource::<VfxSharedAssets>()
            .add_systems(Startup, setup_vfx_assets)
            .add_systems(Update, (handle_shatter_events, handle_spark_events, handle_victory_burst))
            .add_systems(FixedUpdate, step_vfx_physics_120hz);
    }
}

#[derive(Resource, Default)]
struct VfxSharedAssets {
    shard_mesh: Handle<Mesh>,
    spark_mesh: Handle<Mesh>,
    shard_mats: HashMap<u32, Handle<StandardMaterial>>,
    spark_mats: HashMap<u32, Handle<StandardMaterial>>,
    rng_state: u32,
}

impl VfxSharedAssets {
    fn next_f32(&mut self) -> f32 {
        self.rng_state = self.rng_state.wrapping_mul(1664525).wrapping_add(1013904223);
        ((self.rng_state >> 8) as f32) / 16777216.0
    }
}

#[derive(Component)]
struct RigidShard {
    vel: Vec3,
    ang_vel: Vec3,
    life: f32,
    max_life: f32,
    base_scale: f32,
    gravity: f32,
    restitution: f32,
}

#[derive(Component)]
struct SparkParticle {
    vel: Vec3,
    life: f32,
    max_life: f32,
    base_scale: f32,
}

fn setup_vfx_assets(mut meshes: ResMut<Assets<Mesh>>, mut vfx_assets: ResMut<VfxSharedAssets>) {
    // Faceted octahedral diamond shard mesh (shared across all shards for zero-alloc instancing)
    vfx_assets.shard_mesh = meshes.add(Sphere::new(0.16).mesh().ico(0).unwrap());
    vfx_assets.spark_mesh = meshes.add(Sphere::new(0.055).mesh().ico(0).unwrap());
    vfx_assets.rng_state = 0xCAFE_BABE;
}

fn handle_shatter_events(
    mut commands: Commands,
    mut events: EventReader<SpawnShatterEvent>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut vfx: ResMut<VfxSharedAssets>,
    mut spark_writer: EventWriter<SpawnSparksEvent>,
    state: Res<GameState>,
) {
    let mult = state.quality.shard_multiplier();
    for ev in events.read() {
        let count = ((ev.count as f32) * mult).round().max(4.0) as usize;
        let mat = vfx
            .shard_mats
            .entry(ev.color_hex)
            .or_insert_with(|| {
                let base_col = hex_to_color(ev.color_hex);
                let lin = LinearRgba::from(base_col);
                materials.add(StandardMaterial {
                    base_color: base_col,
                    emissive: LinearRgba::new(lin.red * 2.2, lin.green * 2.2, lin.blue * 2.2, 1.0),
                    perceptual_roughness: 0.14,
                    metallic: 0.25,
                    ..default()
                })
            })
            .clone();

        for i in 0..count {
            let angle = (i as f32 / count as f32) * TAU + (vfx.next_f32() - 0.5) * 0.4;
            let speed = 2.4 + vfx.next_f32() * 4.2;
            let scale = 0.55 + vfx.next_f32() * 0.95;
            let pos = Vec3::new(
                ev.origin.x + (vfx.next_f32() - 0.5) * 0.45,
                ev.origin.y + 0.15 + vfx.next_f32() * 0.35,
                ev.origin.z + (vfx.next_f32() - 0.5) * 0.45,
            );
            let rot = Quat::from_euler(
                EulerRot::XYZ,
                vfx.next_f32() * TAU,
                vfx.next_f32() * TAU,
                vfx.next_f32() * TAU,
            );
            let vel = Vec3::new(angle.cos() * speed, 3.2 + vfx.next_f32() * 4.6, angle.sin() * speed);
            let ang_vel = Vec3::new(
                (vfx.next_f32() - 0.5) * 14.0,
                (vfx.next_f32() - 0.5) * 14.0,
                (vfx.next_f32() - 0.5) * 14.0,
            );
            let max_life = 1.15 + vfx.next_f32() * 0.55;

            commands.spawn((
                Mesh3d(vfx.shard_mesh.clone()),
                MeshMaterial3d(mat.clone()),
                Transform::from_translation(pos)
                    .with_rotation(rot)
                    .with_scale(Vec3::new(scale, scale * 0.72, scale * 1.35)),
                RigidShard {
                    vel,
                    ang_vel,
                    life: 0.0,
                    max_life,
                    base_scale: scale,
                    gravity: -15.5,
                    restitution: 0.52,
                },
            ));
        }

        spark_writer.send(SpawnSparksEvent {
            origin: ev.origin,
            color_hex: ev.color_hex,
            count: 24,
            speed: 4.8,
        });
    }
}

fn handle_spark_events(
    mut commands: Commands,
    mut events: EventReader<SpawnSparksEvent>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut vfx: ResMut<VfxSharedAssets>,
    state: Res<GameState>,
) {
    let mult = state.quality.shard_multiplier();
    for ev in events.read() {
        let count = ((ev.count as f32) * mult).round().max(3.0) as usize;
        let mat = vfx
            .spark_mats
            .entry(ev.color_hex)
            .or_insert_with(|| {
                let base_col = hex_to_color(ev.color_hex);
                let lin = LinearRgba::from(base_col);
                materials.add(StandardMaterial {
                    base_color: Color::WHITE,
                    emissive: LinearRgba::new(
                        lin.red * 3.5 + 0.5,
                        lin.green * 3.5 + 0.5,
                        lin.blue * 3.5 + 0.5,
                        1.0,
                    ),
                    unlit: true,
                    ..default()
                })
            })
            .clone();

        for _ in 0..count {
            let theta = vfx.next_f32() * TAU;
            let spd = (0.35 + vfx.next_f32() * 0.85) * ev.speed;
            let pos = Vec3::new(
                ev.origin.x + (vfx.next_f32() - 0.5) * 0.25,
                ev.origin.y + 0.08 + vfx.next_f32() * 0.2,
                ev.origin.z + (vfx.next_f32() - 0.5) * 0.25,
            );
            let vel = Vec3::new(theta.cos() * spd, 1.4 + vfx.next_f32() * 3.4, theta.sin() * spd);
            let max_life = 0.42 + vfx.next_f32() * 0.45;
            let base_scale = 0.7 + vfx.next_f32() * 0.8;

            commands.spawn((
                Mesh3d(vfx.spark_mesh.clone()),
                MeshMaterial3d(mat.clone()),
                Transform::from_translation(pos).with_scale(Vec3::splat(base_scale)),
                SparkParticle {
                    vel,
                    life: 0.0,
                    max_life,
                    base_scale,
                },
            ));
        }
    }
}

fn handle_victory_burst(
    mut events: EventReader<SpawnVictoryBurstEvent>,
    mut shatter_writer: EventWriter<SpawnShatterEvent>,
    mut vfx: ResMut<VfxSharedAssets>,
) {
    let colors = [0x00f0ff, 0xff2ad4, 0x3dff5e, 0xffc824, 0xa64dff];
    for ev in events.read() {
        for &c in &colors {
            let offset = Vec3::new(
                (vfx.next_f32() - 0.5) * 2.5,
                0.8,
                (vfx.next_f32() - 0.5) * 2.5,
            );
            shatter_writer.send(SpawnShatterEvent {
                origin: ev.center + offset,
                color_hex: c,
                count: 8,
            });
        }
    }
}

fn step_vfx_physics_120hz(
    mut commands: Commands,
    fixed_time: Res<Time<Fixed>>,
    state: Res<GameState>,
    mut shards: Query<(Entity, &mut Transform, &mut RigidShard), Without<SparkParticle>>,
    mut sparks: Query<(Entity, &mut Transform, &mut SparkParticle), Without<RigidShard>>,
) {
    let dt = fixed_time.delta_secs();
    let half = state.board_half_extent();

    for (entity, mut tf, mut s) in &mut shards {
        s.life += dt;
        if s.life >= s.max_life {
            commands.entity(entity).despawn();
            continue;
        }
        s.vel.y += s.gravity * dt;
        tf.translation += s.vel * dt;
        let dq = Quat::from_euler(EulerRot::XYZ, s.ang_vel.x * dt, s.ang_vel.y * dt, s.ang_vel.z * dt);
        tf.rotation = (dq * tf.rotation).normalize();

        // Rigid bounce against the holographic board top plane (y = 0.08)
        if tf.translation.y < 0.08
            && tf.translation.x.abs() <= half
            && tf.translation.z.abs() <= half
            && s.vel.y < 0.0
        {
            tf.translation.y = 0.08;
            s.vel.y = -s.vel.y * s.restitution;
            s.vel.x *= 0.84;
            s.vel.z *= 0.84;
            s.ang_vel *= 0.85;
        }

        let t = s.life / s.max_life;
        let shrink = if t > 0.65 {
            (1.0 - (t - 0.65) / 0.35).max(0.01)
        } else {
            1.0
        };
        let sc = s.base_scale * shrink;
        tf.scale = Vec3::new(sc, sc * 0.72, sc * 1.35);
    }

    for (entity, mut tf, mut p) in &mut sparks {
        p.life += dt;
        if p.life >= p.max_life {
            commands.entity(entity).despawn();
            continue;
        }
        p.vel.y -= 7.5 * dt;
        tf.translation += p.vel * dt;
        if tf.translation.y < 0.05
            && tf.translation.x.abs() <= half
            && tf.translation.z.abs() <= half
            && p.vel.y < 0.0
        {
            tf.translation.y = 0.05;
            p.vel.y = p.vel.y.abs() * 0.45;
        }
        let fade = (1.0 - p.life / p.max_life).max(0.01);
        tf.scale = Vec3::splat(p.base_scale * fade);
    }
}
