use bevy::ecs::system::SystemParam;
use bevy::input::mouse::MouseMotion;
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use bevy::window::PrimaryWindow;
use std::collections::HashSet;

use crate::board::{
    HintEntity, LevelEntity, PieceEntity, PreviewEntity, SceneHandles, VictoryStarEntity,
};
use crate::camera::MainGameCamera;
use crate::cutscene::{CutsceneAfter, PlayCutsceneEvent};
use crate::levels::{edge_key, match_allowed_shape, CellCoord};
use crate::materials::{
    CrystalShellMaterial, CrystalUniforms, HoloBoardMaterial, HoloGhostMaterial,
    HoloGhostUniforms, LaserWallMaterial, PlasmaRibbonMaterial,
};
use crate::save::{save_progress, trigger_haptics};
use crate::state::{
    hex_to_color, hex_to_linear_vec4, CalloutEvent, GameActionEvent, GameAssets, GameState,
    LoadLevelEvent, PlacedPieceData, ScreenState, SfxEvent, SfxKind, SpawnShatterEvent,
    SpawnSparksEvent, SpawnVictoryBurstEvent, NEON_PALETTE,
};
use crate::story::CutsceneId;

pub struct NeonGameplayPlugin;

impl Plugin for NeonGameplayPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                tick_clock_and_animations,
                spawn_title_demo_pieces,
                handle_keyboard_shortcuts,
                handle_camera_orbit_input,
                handle_pointer_gameplay,
                handle_game_actions,
                update_ai_autoplay,
            ),
        );
    }
}

#[derive(SystemParam)]
struct GameplayRenderAssets<'w> {
    meshes: ResMut<'w, Assets<Mesh>>,
    std_mats: ResMut<'w, Assets<StandardMaterial>>,
    crystal_mats: ResMut<'w, Assets<CrystalShellMaterial>>,
    board_mats: ResMut<'w, Assets<HoloBoardMaterial>>,
    laser_mats: ResMut<'w, Assets<LaserWallMaterial>>,
    ribbon_mats: ResMut<'w, Assets<PlasmaRibbonMaterial>>,
    ghost_mats: ResMut<'w, Assets<HoloGhostMaterial>>,
}

#[derive(SystemParam)]
struct PointerContext<'w, 's> {
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    cam_q: Query<'w, 's, (&'static Camera, &'static GlobalTransform), With<MainGameCamera>>,
    mouse_buttons: Res<'w, ButtonInput<MouseButton>>,
    touches: Res<'w, Touches>,
    ui_interactions: Query<'w, 's, &'static Interaction, With<Button>>,
}

#[derive(SystemParam)]
struct GameplayEvents<'w> {
    sfx: EventWriter<'w, SfxEvent>,
    callout: EventWriter<'w, CalloutEvent>,
    sparks: EventWriter<'w, SpawnSparksEvent>,
    shatter: EventWriter<'w, SpawnShatterEvent>,
    victory_burst: EventWriter<'w, SpawnVictoryBurstEvent>,
    cutscene: EventWriter<'w, PlayCutsceneEvent>,
}

fn tick_clock_and_animations(
    time: Res<Time>,
    screen: Res<State<ScreenState>>,
    mut state: ResMut<GameState>,
    handles: Res<SceneHandles>,
    mut piece_q: Query<(&PieceEntity, &mut Transform), Without<VictoryStarEntity>>,
    mut star_q: Query<(&VictoryStarEntity, &mut Transform), Without<PieceEntity>>,
    mut spark_writer: EventWriter<SpawnSparksEvent>,
) {
    let raw_dt = time.delta_secs();
    if raw_dt > 0.0001 {
        let inst_fps = (1.0 / raw_dt).clamp(1.0, 240.0);
        state.smoothed_fps = state.smoothed_fps * 0.92 + inst_fps * 0.08;
    }

    let dt = raw_dt.min(0.05);
    if state.hitstop_timer > 0.0 {
        state.hitstop_timer = (state.hitstop_timer - dt).max(0.0);
        return;
    }

    state.clock_time += dt;
    if *screen.get() == ScreenState::Play {
        state.level_elapsed += dt;
    }

    // Spring slam-in animation for placed crystal pieces
    for (_, mut tf) in &mut piece_q {
        if tf.translation.y > 0.001 {
            tf.translation.y = (tf.translation.y * 0.001f32.powf(dt)).max(0.0);
        }
    }

    // Spin & float 3D Victory Stars
    let t = state.clock_time;
    for (star, mut tf) in &mut star_q {
        tf.rotation = Quat::from_rotation_y(t * 1.45 + star.index as f32 * 0.8);
        tf.translation.y = star.base_y + (t * 2.5 + star.index as f32).sin() * 0.14;
    }

    // Ambient golden sparks along active laser walls
    state.laser_spark_timer += dt;
    if state.laser_spark_timer > 0.32 && !handles.laser_positions.is_empty() {
        state.laser_spark_timer = 0.0;
        let idx = ((state.clock_time * 13.0) as usize) % handles.laser_positions.len();
        spark_writer.send(SpawnSparksEvent {
            origin: handles.laser_positions[idx],
            color_hex: 0xffc436,
            count: 3,
            speed: 1.4,
        });
    }
}

fn spawn_title_demo_pieces(
    mut commands: Commands,
    mut events: EventReader<LoadLevelEvent>,
    mut state: ResMut<GameState>,
    handles: Res<SceneHandles>,
    mut gfx: GameplayRenderAssets,
) {
    let Some(ev) = events.read().last() else { return };
    if !ev.title_demo {
        return;
    }
    let sol = state.level_cfg.solution.clone();
    if sol.len() >= 2 {
        for sp in sol.iter().take(2) {
            spawn_crystal_piece_internal(
                &mut commands,
                &mut state,
                &handles,
                &mut gfx,
                &sp.cells,
                sp.color_index,
                true,
            );
        }
    }
}

fn handle_keyboard_shortcuts(
    keys: Res<ButtonInput<KeyCode>>,
    screen: Res<State<ScreenState>>,
    mut state: ResMut<GameState>,
    mut actions: EventWriter<GameActionEvent>,
) {
    if matches!(
        *screen.get(),
        ScreenState::Cutscene | ScreenState::StoryArchive
    ) {
        return;
    }
    if keys.just_pressed(KeyCode::KeyS) || keys.just_pressed(KeyCode::Digit1) {
        actions.send(GameActionEvent::ToggleSmash);
    }
    if keys.just_pressed(KeyCode::KeyZ)
        || keys.just_pressed(KeyCode::KeyU)
        || keys.just_pressed(KeyCode::Digit2)
    {
        actions.send(GameActionEvent::Undo);
    }
    if keys.just_pressed(KeyCode::KeyH) || keys.just_pressed(KeyCode::Digit3) {
        actions.send(GameActionEvent::Hint);
    }
    if keys.just_pressed(KeyCode::KeyR) {
        actions.send(GameActionEvent::Reset);
    }
    if keys.just_pressed(KeyCode::KeyA) {
        actions.send(GameActionEvent::ToggleAi);
    }
    if keys.just_pressed(KeyCode::KeyM) {
        actions.send(GameActionEvent::ToggleMute);
    }
    if keys.just_pressed(KeyCode::KeyL) {
        actions.send(GameActionEvent::OpenLevels);
    }
    if keys.just_pressed(KeyCode::KeyF) {
        actions.send(GameActionEvent::TogglePerfHud);
    }
    if keys.just_pressed(KeyCode::KeyQ) {
        actions.send(GameActionEvent::CycleQuality);
    }
    if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space) {
        match *screen.get() {
            ScreenState::Title => {
                actions.send(GameActionEvent::Play);
            }
            ScreenState::Victory => {
                actions.send(GameActionEvent::NextLevel);
            }
            _ => {}
        }
    }
    if keys.pressed(KeyCode::ArrowLeft) {
        state.camera_target_yaw += 0.035;
    }
    if keys.pressed(KeyCode::ArrowRight) {
        state.camera_target_yaw -= 0.035;
    }
}

fn handle_camera_orbit_input(
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mut motion_events: EventReader<MouseMotion>,
    mut state: ResMut<GameState>,
) {
    if !mouse_buttons.pressed(MouseButton::Right) {
        motion_events.clear();
        return;
    }
    for ev in motion_events.read() {
        state.camera_target_yaw -= ev.delta.x * 0.0055;
        state.camera_pitch_offset =
            (state.camera_pitch_offset + ev.delta.y * 0.004).clamp(-0.45, 0.45);
    }
}

fn is_out_of_board_bounds(
    state: &GameState,
    cursor_pos: Vec2,
    window: &Window,
    camera: &Camera,
    cam_tf: &GlobalTransform,
) -> bool {
    let Some(pt) = raycast_board_plane(cursor_pos, window, camera, cam_tf) else {
        return true;
    };
    let half = state.board_half_extent();
    pt.x.abs() > half || pt.z.abs() > half
}

fn apply_orbit_drag_delta(state: &mut GameState, pos: Vec2) {
    if let Some(last) = state.orbit_last_pos {
        let delta = pos - last;
        state.camera_target_yaw -= delta.x * 0.0075;
        state.camera_pitch_offset =
            (state.camera_pitch_offset + delta.y * 0.0045).clamp(-0.45, 0.45);
    }
    state.orbit_last_pos = Some(pos);
}

fn raycast_board_plane(
    cursor_pos: Vec2,
    window: &Window,
    camera: &Camera,
    cam_tf: &GlobalTransform,
) -> Option<Vec3> {
    let win_size = window.size();
    let vp_pos = if let Some(vp_size) = camera.logical_viewport_size() {
        if win_size.x > 0.0 && win_size.y > 0.0 {
            cursor_pos * (vp_size / win_size)
        } else {
            cursor_pos
        }
    } else {
        cursor_pos
    };
    let ray = camera.viewport_to_world(cam_tf, vp_pos).ok()?;
    let plane_y = 0.02;
    let denom = ray.direction.y;
    if denom.abs() < 1e-5 {
        return None;
    }
    let t = (plane_y - ray.origin.y) / denom;
    if t < 0.0 {
        return None;
    }
    Some(ray.origin + ray.direction * t)
}

#[allow(clippy::too_many_arguments)]
fn handle_pointer_gameplay(
    mut commands: Commands,
    screen: Res<State<ScreenState>>,
    mut next_screen: ResMut<NextState<ScreenState>>,
    mut state: ResMut<GameState>,
    handles: Res<SceneHandles>,
    assets: Res<GameAssets>,
    ptr: PointerContext,
    mut gfx: GameplayRenderAssets,
    preview_q: Query<Entity, With<PreviewEntity>>,
    hint_q: Query<Entity, With<HintEntity>>,
    mut cursor_light_q: Query<(&mut PointLight, &mut Transform)>,
    mut ribbon_vis_q: Query<&mut Visibility>,
    mut ev: GameplayEvents,
) {
    let cur_screen = *screen.get();
    if matches!(
        cur_screen,
        ScreenState::Levels | ScreenState::Cutscene | ScreenState::StoryArchive
    ) {
        state.orbit_active = false;
        state.orbit_last_pos = None;
        state.active_touch_id = None;
        return;
    }

    let Ok(window) = ptr.windows.get_single() else { return };
    let Ok((camera, cam_tf)) = ptr.cam_q.get_single() else { return };

    // Ignore board clicks if pointer is interacting with any HUD button
    let ui_busy = ptr.ui_interactions
        .iter()
        .any(|i| *i == Interaction::Pressed || *i == Interaction::Hovered);

    let mut just_down_pos: Option<Vec2> = None;
    let mut move_pos: Option<Vec2> = None;
    let mut just_up = false;

    if let Some(touch) = ptr.touches.iter_just_pressed().next() {
        if !ui_busy {
            state.active_touch_id = Some(touch.id());
            just_down_pos = Some(touch.position());
        }
    } else if let Some(tid) = state.active_touch_id {
        if let Some(touch) = ptr.touches.get_pressed(tid) {
            move_pos = Some(touch.position());
        } else {
            state.active_touch_id = None;
            just_up = true;
        }
    } else {
        if ptr.mouse_buttons.just_pressed(MouseButton::Left) && !ui_busy {
            just_down_pos = window.cursor_position();
        }
        if let Some(pos) = window.cursor_position() {
            move_pos = Some(pos);
        }
        if ptr.mouse_buttons.just_released(MouseButton::Left) {
            just_up = true;
        }
    }

    // Continue or finish active out-of-bounds drag rotation
    if state.orbit_active {
        if just_up {
            state.orbit_active = false;
            state.orbit_last_pos = None;
        } else if let Some(pos) = move_pos {
            apply_orbit_drag_delta(&mut state, pos);
        }
        return;
    }

    // Start rotating when dragging outside board bounds (or outside UI on Title/Victory)
    if let Some(pos) = just_down_pos {
        if cur_screen != ScreenState::Play
            || is_out_of_board_bounds(&state, pos, window, camera, cam_tf)
        {
            state.orbit_active = true;
            state.orbit_last_pos = Some(pos);
            return;
        }
    }

    if cur_screen != ScreenState::Play {
        return;
    }

    // Update hover cursor UV on holographic board shader
    if let Some(pos) = just_down_pos.or(move_pos) {
        if let Some(pt) = raycast_board_plane(pos, window, camera, cam_tf) {
            let span = state.level_cfg.grid_size as f32 * state.cell_size;
            let u = (pt.x + span * 0.5) / span;
            let v = (pt.z + span * 0.5) / span;
            if let Some(bm_h) = &handles.holo_board_mat {
                if let Some(bm) = gfx.board_mats.get_mut(bm_h) {
                    let in_board = (0.0..=1.0).contains(&u) && (0.0..=1.0).contains(&v);
                    bm.uniforms.cursor_and_shock.x = u;
                    bm.uniforms.cursor_and_shock.y = v;
                    bm.uniforms.params.z = if in_board { 1.0 } else { 0.0 };
                }
            }
            state.hovered_cell = state.world_to_cell(pt);
        }
    }

    // Highlight smash target on hover
    if state.smash_mode {
        let hover_pid = state
            .hovered_cell
            .map(|(r, c)| state.occupied_by[r as usize][c as usize])
            .unwrap_or(-1);
        for p in &state.placed_pieces {
            let target_val = if p.id as i32 == hover_pid { 1.0 } else { 0.35 };
            for mh in &p.shell_materials {
                if let Some(m) = gfx.crystal_mats.get_mut(mh) {
                    m.uniforms.fx_params.z = target_val;
                }
            }
        }
    }

    // Pointer DOWN
    if let Some(pos) = just_down_pos {
        if state.ai_enabled {
            state.ai_enabled = false;
            state.traced_cells.clear();
            state.traced_set.clear();
            state.ribbon_points.clear();
            clear_entities(&mut commands, &preview_q);
            ev.callout.send(CalloutEvent {
                text: "MANUAL CONTROL".into(),
                color: hex_to_color(0x00f0ff),
            });
            state.ui_dirty = true;
        }

        if let Some(pt) = raycast_board_plane(pos, window, camera, cam_tf) {
            if let Some((r, c)) = state.world_to_cell(pt) {
                if state.smash_mode {
                    let pid = state.occupied_by[r as usize][c as usize];
                    if pid > 0 {
                        smash_piece_internal(
                            &mut commands,
                            &mut state,
                            &handles,
                            &mut gfx,
                            &mut ev,
                            pid as u32,
                        );
                    } else {
                        ev.callout.send(CalloutEvent {
                            text: "TAP A BLOCK TO SMASH".into(),
                            color: hex_to_color(0xff4d6d),
                        });
                    }
                    return;
                }

                if state.occupied_by[r as usize][c as usize] == -1 {
                    state.is_drawing = true;
                    state.traced_cells = vec![(r, c)];
                    state.traced_set = HashSet::from([(r, c)]);
                    let mut wp = state.cell_to_world(r, c);
                    wp.y = 0.24;
                    state.ribbon_points = vec![wp];
                    ev.sfx.send(SfxEvent {
                        kind: SfxKind::Tick,
                        pitch: 0.95,
                        volume: 0.65,
                        cooldown_ms: 30.0,
                    });
                    trigger_haptics(10);
                    rebuild_preview_and_ribbon(
                        &mut commands,
                        &state,
                        &handles,
                        &mut gfx,
                        &preview_q,
                        &mut ribbon_vis_q,
                    );
                }
            }
        }
    }

    // Pointer MOVE while drawing
    if state.is_drawing {
        if let Some(pos) = move_pos {
            if let Some(pt) = raycast_board_plane(pos, window, camera, cam_tf) {
                if let Some(cl) = handles.cursor_light {
                    if let Ok((mut pl, mut tf)) = cursor_light_q.get_mut(cl) {
                        tf.translation = Vec3::new(pt.x, 0.58, pt.z);
                        pl.intensity = 14_000.0;
                    }
                }
                if let Some((r, c)) = state.world_to_cell(pt) {
                    if state.traced_cells.len() >= 2
                        && state.traced_cells[state.traced_cells.len() - 2] == (r, c)
                    {
                        if let Some(removed) = state.traced_cells.pop() {
                            state.traced_set.remove(&removed);
                            state.ribbon_points.pop();
                            ev.sfx.send(SfxEvent {
                                kind: SfxKind::Tick,
                                pitch: 0.82,
                                volume: 0.6,
                                cooldown_ms: 30.0,
                            });
                            rebuild_preview_and_ribbon(
                                &mut commands,
                                &state,
                                &handles,
                                &mut gfx,
                                &preview_q,
                                &mut ribbon_vis_q,
                            );
                        }
                    } else if !state.traced_set.contains(&(r, c))
                        && state.occupied_by[r as usize][c as usize] == -1
                        && state.traced_cells.len() < 6
                    {
                        let mut connected = false;
                        let mut blocked_by_laser = false;
                        for &(tr, tc) in state.traced_cells.iter().rev() {
                            if (tr - r).abs() + (tc - c).abs() == 1 {
                                if state.laser_set.contains(&edge_key(tr, tc, r, c)) {
                                    blocked_by_laser = true;
                                } else {
                                    connected = true;
                                    break;
                                }
                            }
                        }

                        if connected {
                            state.traced_cells.push((r, c));
                            state.traced_set.insert((r, c));
                            let mut wp = state.cell_to_world(r, c);
                            wp.y = 0.24;
                            state.ribbon_points.push(wp);
                            ev.sfx.send(SfxEvent {
                                kind: SfxKind::Tick,
                                pitch: 0.92 + state.traced_cells.len() as f32 * 0.09,
                                volume: 0.65,
                                cooldown_ms: 30.0,
                            });
                            trigger_haptics(8);
                            ev.sparks.send(SpawnSparksEvent {
                                origin: state.cell_to_world(r, c),
                                color_hex: 0x00f0ff,
                                count: 6,
                                speed: 1.8,
                            });
                            rebuild_preview_and_ribbon(
                                &mut commands,
                                &state,
                                &handles,
                                &mut gfx,
                                &preview_q,
                                &mut ribbon_vis_q,
                            );
                        } else if blocked_by_laser {
                            ev.sfx.send(SfxEvent {
                                kind: SfxKind::Laser,
                                pitch: 1.15,
                                volume: 0.55,
                                cooldown_ms: 180.0,
                            });
                            trigger_haptics(22);
                            state.shake_intensity = state.shake_intensity.max(0.12);
                            ev.sparks.send(SpawnSparksEvent {
                                origin: pt,
                                color_hex: 0xffb824,
                                count: 16,
                                speed: 3.6,
                            });
                            for (_, lm) in gfx.laser_mats.iter_mut() {
                                lm.uniforms.params.y = 1.0;
                            }
                            ev.callout.send(CalloutEvent {
                                text: "LASER WALL BLOCKED!".into(),
                                color: hex_to_color(0xffb824),
                            });
                        }
                    }
                }
            }
        }
    }

    // Pointer UP
    if just_up && state.is_drawing {
        state.is_drawing = false;
        if let Some(cl) = handles.cursor_light {
            if let Ok((mut pl, _)) = cursor_light_q.get_mut(cl) {
                pl.intensity = 0.0;
            }
        }
        if let Some(re) = handles.ribbon_entity {
            if let Ok(mut vis) = ribbon_vis_q.get_mut(re) {
                *vis = Visibility::Hidden;
            }
        }

        let traced = state.traced_cells.clone();
        if match_allowed_shape(&traced, &state.level_cfg.allowed_shape_ids, &state.laser_set)
            .is_some()
        {
            let color_idx = pick_non_adjacent_color(&state, &traced);
            complete_piece_placement(
                &mut commands,
                &mut state,
                &handles,
                &assets,
                &mut gfx,
                &mut next_screen,
                &mut ev,
                &traced,
                color_idx,
            );
            clear_entities(&mut commands, &hint_q);
        } else if traced.len() >= 2 {
            ev.sfx.send(SfxEvent {
                kind: SfxKind::Laser,
                pitch: 0.75,
                volume: 0.35,
                cooldown_ms: 80.0,
            });
            ev.callout.send(CalloutEvent {
                text: "MATCH ALLOWED SHAPES".into(),
                color: hex_to_color(0xff6b9d),
            });
        }

        state.traced_cells.clear();
        state.traced_set.clear();
        state.ribbon_points.clear();
        clear_entities(&mut commands, &preview_q);
    }
}

fn start_level_or_cutscene(
    lvl: u32,
    state: &mut GameState,
    next_screen: &mut ResMut<NextState<ScreenState>>,
    load_writer: &mut EventWriter<LoadLevelEvent>,
    cutscene_writer: &mut EventWriter<PlayCutsceneEvent>,
) {
    state.ai_enabled = false;
    if let Some(cid) = CutsceneId::pre_level_cutscene(lvl) {
        if !state.save.has_seen_cutscene(cid.key()) {
            cutscene_writer.send(PlayCutsceneEvent {
                id: cid,
                after: CutsceneAfter::LoadLevel(lvl),
                mark_seen: true,
            });
            return;
        }
    }
    next_screen.set(ScreenState::Play);
    load_writer.send(LoadLevelEvent {
        level: lvl,
        title_demo: false,
    });
}

#[allow(clippy::too_many_arguments)]
fn handle_game_actions(
    mut commands: Commands,
    mut actions: EventReader<GameActionEvent>,
    screen: Res<State<ScreenState>>,
    mut next_screen: ResMut<NextState<ScreenState>>,
    mut state: ResMut<GameState>,
    handles: Res<SceneHandles>,
    mut gfx: GameplayRenderAssets,
    preview_q: Query<Entity, With<PreviewEntity>>,
    hint_q: Query<Entity, With<HintEntity>>,
    mut ribbon_vis_q: Query<&mut Visibility>,
    mut load_writer: EventWriter<LoadLevelEvent>,
    mut ev: GameplayEvents,
) {
    for &action in actions.read() {
        match action {
            GameActionEvent::Play => {
                ev.sfx.send(SfxEvent {
                    kind: SfxKind::Place,
                    pitch: 1.1,
                    volume: 0.65,
                    cooldown_ms: 35.0,
                });
                let lvl = state.level_cfg.level;
                start_level_or_cutscene(
                    lvl,
                    &mut state,
                    &mut next_screen,
                    &mut load_writer,
                    &mut ev.cutscene,
                );
            }
            GameActionEvent::OpenLevels => {
                ev.sfx.send(SfxEvent::simple(SfxKind::Tick));
                if *screen.get() == ScreenState::Levels {
                    next_screen.set(ScreenState::Play);
                } else {
                    next_screen.set(ScreenState::Levels);
                }
                state.ui_dirty = true;
            }
            GameActionEvent::SelectLevel(lvl) => {
                ev.sfx.send(SfxEvent {
                    kind: SfxKind::Place,
                    pitch: 1.05,
                    volume: 0.65,
                    cooldown_ms: 35.0,
                });
                start_level_or_cutscene(
                    lvl,
                    &mut state,
                    &mut next_screen,
                    &mut load_writer,
                    &mut ev.cutscene,
                );
            }
            GameActionEvent::ToggleSmash => {
                if *screen.get() != ScreenState::Play {
                    continue;
                }
                if state.placed_pieces.is_empty() {
                    ev.callout.send(CalloutEvent {
                        text: "PLACE A SHAPE FIRST".into(),
                        color: hex_to_color(0x00f0ff),
                    });
                    continue;
                }
                state.smash_mode = !state.smash_mode;
                ev.sfx.send(SfxEvent {
                    kind: SfxKind::Tick,
                    pitch: if state.smash_mode { 1.25 } else { 0.85 },
                    volume: 0.65,
                    cooldown_ms: 35.0,
                });
                let target_val = if state.smash_mode { 0.35 } else { 0.0 };
                for p in &state.placed_pieces {
                    for mh in &p.shell_materials {
                        if let Some(m) = gfx.crystal_mats.get_mut(mh) {
                            m.uniforms.fx_params.z = target_val;
                        }
                    }
                }
                if state.smash_mode {
                    ev.callout.send(CalloutEvent {
                        text: "TAP BLOCK TO SMASH".into(),
                        color: hex_to_color(0xff2ad4),
                    });
                }
                state.ui_dirty = true;
            }
            GameActionEvent::Undo => {
                if *screen.get() != ScreenState::Play || state.placed_pieces.is_empty() {
                    continue;
                }
                perform_undo_internal(&mut commands, &mut state, &mut ev);
            }
            GameActionEvent::Hint => {
                if *screen.get() != ScreenState::Play {
                    continue;
                }
                if state.hint_charges == 0 {
                    ev.callout.send(CalloutEvent {
                        text: "NO HINTS LEFT".into(),
                        color: hex_to_color(0xffb824),
                    });
                    continue;
                }
                let target = state
                    .level_cfg
                    .solution
                    .iter()
                    .find(|sp| {
                        sp.cells
                            .iter()
                            .all(|&(r, c)| state.occupied_by[r as usize][c as usize] == -1)
                    })
                    .cloned();
                let Some(sp) = target else {
                    ev.callout.send(CalloutEvent {
                        text: "UNDO OR SMASH CONFLICT!".into(),
                        color: hex_to_color(0xffb824),
                    });
                    ev.sfx.send(SfxEvent {
                        kind: SfxKind::Laser,
                        pitch: 0.85,
                        volume: 0.4,
                        cooldown_ms: 60.0,
                    });
                    continue;
                };
                state.hint_charges -= 1;
                clear_entities(&mut commands, &hint_q);

                let hint_mat = gfx.ghost_mats.add(HoloGhostMaterial {
                    uniforms: HoloGhostUniforms {
                        color: hex_to_linear_vec4(0xffd036, 1.0),
                        params: Vec4::new(state.clock_time, 0.88, 0.0, 0.0),
                    },
                });
                let box_mesh = gfx
                    .meshes
                    .add(Cuboid::new(state.cell_size * 0.88, 0.44, state.cell_size * 0.88));
                for &(r, c) in &sp.cells {
                    let wp = state.cell_to_world(r, c);
                    commands.spawn((
                        LevelEntity,
                        HintEntity,
                        Mesh3d(box_mesh.clone()),
                        MeshMaterial3d(hint_mat.clone()),
                        Transform::from_xyz(wp.x, 0.24, wp.z),
                    ));
                }
                ev.sfx.send(SfxEvent {
                    kind: SfxKind::Place,
                    pitch: 1.35,
                    volume: 0.5,
                    cooldown_ms: 35.0,
                });
                ev.callout.send(CalloutEvent {
                    text: "TRACE THE GOLDEN GHOST!".into(),
                    color: hex_to_color(0xffd036),
                });
                state.ui_dirty = true;
            }
            GameActionEvent::Reset => {
                ev.sfx.send(SfxEvent::simple(SfxKind::Tick));
                let lvl = state.level_cfg.level;
                state.ai_enabled = false;
                load_writer.send(LoadLevelEvent {
                    level: lvl,
                    title_demo: false,
                });
            }
            GameActionEvent::ToggleAi => {
                if *screen.get() == ScreenState::Title || *screen.get() == ScreenState::Levels {
                    let lvl = state.level_cfg.level;
                    next_screen.set(ScreenState::Play);
                    load_writer.send(LoadLevelEvent {
                        level: lvl,
                        title_demo: false,
                    });
                }
                state.ai_enabled = !state.ai_enabled;
                if state.ai_enabled {
                    state.ai_used_in_level = true;
                    state.smash_mode = false;
                    state.ai_current_piece_cells.clear();
                    state.ai_trace_index = 0;
                    state.ai_step_timer = 0.25;
                    ev.callout.send(CalloutEvent {
                        text: "AI AUTO-PLAY ACTIVE".into(),
                        color: hex_to_color(0x00f0ff),
                    });
                } else {
                    state.traced_cells.clear();
                    state.traced_set.clear();
                    state.ribbon_points.clear();
                    clear_entities(&mut commands, &preview_q);
                    if let Some(re) = handles.ribbon_entity {
                        if let Ok(mut vis) = ribbon_vis_q.get_mut(re) {
                            *vis = Visibility::Hidden;
                        }
                    }
                    ev.callout.send(CalloutEvent {
                        text: "AI PAUSED".into(),
                        color: hex_to_color(0xa64dff),
                    });
                }
                state.ui_dirty = true;
            }
            GameActionEvent::ToggleMute => {
                state.save.muted = !state.save.muted;
                save_progress(&state.save);
                state.ui_dirty = true;
            }
            GameActionEvent::NextLevel => {
                ev.sfx.send(SfxEvent {
                    kind: SfxKind::Place,
                    pitch: 1.15,
                    volume: 0.65,
                    cooldown_ms: 35.0,
                });
                let next = (state.level_cfg.level + 1).min(100);
                start_level_or_cutscene(
                    next,
                    &mut state,
                    &mut next_screen,
                    &mut load_writer,
                    &mut ev.cutscene,
                );
            }
            GameActionEvent::CycleQuality => {
                state.quality = state.quality.next();
                state.save.quality_tier = match state.quality {
                    crate::state::QualityTier::High => 0,
                    crate::state::QualityTier::Balanced => 1,
                    crate::state::QualityTier::Battery => 2,
                };
                save_progress(&state.save);
                ev.callout.send(CalloutEvent {
                    text: state.quality.label().into(),
                    color: hex_to_color(0x3dff5e),
                });
                state.ui_dirty = true;
            }
            GameActionEvent::TogglePerfHud => {
                state.show_perf_hud = !state.show_perf_hud;
                state.ui_dirty = true;
            }
            GameActionEvent::OpenStoryArchive
            | GameActionEvent::WatchCutscene(_)
            | GameActionEvent::CutsceneNext
            | GameActionEvent::CutscenePrev
            | GameActionEvent::CutsceneSkip => {}
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn update_ai_autoplay(
    mut commands: Commands,
    time: Res<Time>,
    screen: Res<State<ScreenState>>,
    mut next_screen: ResMut<NextState<ScreenState>>,
    mut state: ResMut<GameState>,
    handles: Res<SceneHandles>,
    assets: Res<GameAssets>,
    mut gfx: GameplayRenderAssets,
    preview_q: Query<Entity, With<PreviewEntity>>,
    mut cursor_light_q: Query<(&mut PointLight, &mut Transform)>,
    mut ribbon_vis_q: Query<&mut Visibility>,
    mut ev: GameplayEvents,
) {
    if !state.ai_enabled || *screen.get() != ScreenState::Play {
        return;
    }

    state.ai_step_timer -= time.delta_secs().min(0.05);
    if state.ai_step_timer > 0.0 {
        return;
    }

    if state.ai_current_piece_cells.is_empty() {
        let next = state
            .level_cfg
            .solution
            .iter()
            .find(|sp| {
                sp.cells
                    .iter()
                    .all(|&(r, c)| state.occupied_by[r as usize][c as usize] == -1)
            })
            .cloned();

        let Some(sp) = next else {
            if !state.placed_pieces.is_empty() {
                perform_undo_internal(&mut commands, &mut state, &mut ev);
                state.ai_step_timer = 0.28;
            }
            return;
        };

        state.ai_current_piece_cells = sp.cells;
        state.ai_trace_index = 0;
        state.traced_cells.clear();
        state.traced_set.clear();
        state.ribbon_points.clear();
    }

    if state.ai_trace_index < state.ai_current_piece_cells.len() {
        let cell = state.ai_current_piece_cells[state.ai_trace_index];
        state.ai_trace_index += 1;
        state.traced_cells.push(cell);
        state.traced_set.insert(cell);
        let mut wp = state.cell_to_world(cell.0, cell.1);
        wp.y = 0.24;
        state.ribbon_points.push(wp);

        if let Some(cl) = handles.cursor_light {
            if let Ok((mut pl, mut tf)) = cursor_light_q.get_mut(cl) {
                tf.translation = Vec3::new(wp.x, 0.58, wp.z);
                pl.intensity = 12_000.0;
            }
        }
        ev.sfx.send(SfxEvent {
            kind: SfxKind::Tick,
            pitch: 0.95 + state.ai_trace_index as f32 * 0.08,
            volume: 0.4,
            cooldown_ms: 30.0,
        });
        rebuild_preview_and_ribbon(
            &mut commands,
            &state,
            &handles,
            &mut gfx,
            &preview_q,
            &mut ribbon_vis_q,
        );
        state.ai_step_timer = 0.10;
    } else {
        let traced = state.traced_cells.clone();
        if match_allowed_shape(&traced, &state.level_cfg.allowed_shape_ids, &state.laser_set)
            .is_some()
        {
            let color_idx = pick_non_adjacent_color(&state, &traced);
            complete_piece_placement(
                &mut commands,
                &mut state,
                &handles,
                &assets,
                &mut gfx,
                &mut next_screen,
                &mut ev,
                &traced,
                color_idx,
            );
        }
        state.traced_cells.clear();
        state.traced_set.clear();
        state.ribbon_points.clear();
        state.ai_current_piece_cells.clear();
        state.ai_trace_index = 0;
        clear_entities(&mut commands, &preview_q);
        if let Some(re) = handles.ribbon_entity {
            if let Ok(mut vis) = ribbon_vis_q.get_mut(re) {
                *vis = Visibility::Hidden;
            }
        }
        if let Some(cl) = handles.cursor_light {
            if let Ok((mut pl, _)) = cursor_light_q.get_mut(cl) {
                pl.intensity = 0.0;
            }
        }
        state.ai_step_timer = 0.18;
    }
}

fn clear_entities<F: bevy::ecs::query::QueryFilter>(
    commands: &mut Commands,
    query: &Query<Entity, F>,
) {
    for ent in query.iter() {
        commands.entity(ent).despawn_recursive();
    }
}

fn pick_non_adjacent_color(state: &GameState, cells: &[CellCoord]) -> usize {
    let mut used = HashSet::new();
    let n = state.level_cfg.grid_size as i32;
    for &(r, c) in cells {
        for (dr, dc) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            let nr = r + dr;
            let nc = c + dc;
            if nr >= 0 && nr < n && nc >= 0 && nc < n {
                let pid = state.occupied_by[nr as usize][nc as usize];
                if pid > 0 {
                    if let Some(p) = state.placed_pieces.iter().find(|x| x.id == pid as u32) {
                        used.insert(p.color_index);
                    }
                }
            }
        }
    }
    let start = state.placed_pieces.len() % NEON_PALETTE.len();
    for i in 0..NEON_PALETTE.len() {
        let cand = (start + i) % NEON_PALETTE.len();
        if !used.contains(&cand) {
            return cand;
        }
    }
    start
}

fn spawn_crystal_piece_internal(
    commands: &mut Commands,
    state: &mut GameState,
    handles: &SceneHandles,
    gfx: &mut GameplayRenderAssets,
    cells: &[CellCoord],
    color_index: usize,
    silent: bool,
) -> Vec3 {
    let piece_id = state.next_piece_id;
    state.next_piece_id += 1;

    let pal_idx = color_index % NEON_PALETTE.len();
    let pal = NEON_PALETTE[pal_idx];
    let nearest_laser = handles
        .laser_positions
        .first()
        .copied()
        .unwrap_or(Vec3::new(0.0, -10.0, 0.0));
    let laser_intensity = if handles.laser_positions.is_empty() {
        0.0
    } else {
        1.65
    };

    let core_mat = handles
        .piece_core_mats
        .get(pal_idx)
        .cloned()
        .unwrap_or_else(|| {
            let lin_hex = LinearRgba::from(hex_to_color(pal.hex));
            gfx.std_mats.add(StandardMaterial {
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
        });
    let rim_mat = handles.piece_rim_mat.clone();

    let shell_mat = gfx.crystal_mats.add(CrystalShellMaterial {
        uniforms: CrystalUniforms {
            color: hex_to_linear_vec4(pal.hex, 1.0),
            core_color: hex_to_linear_vec4(pal.core, 1.0),
            light_dir_time: Vec4::new(0.49, 0.76, 0.40, state.clock_time),
            laser_pos_intensity: Vec4::new(
                nearest_laser.x,
                nearest_laser.y,
                nearest_laser.z,
                laser_intensity,
            ),
            laser_color: hex_to_linear_vec4(0xffaa24, 1.0),
            fx_params: Vec4::new(if silent { 0.0 } else { 1.0 }, 0.0, 0.0, 0.0),
        },
    });

    let (outer_mesh, core_mesh, base_mesh) =
        if (handles.piece_cell_size - state.cell_size).abs() < 1e-4 {
            (
                handles.piece_outer_mesh.clone(),
                handles.piece_core_mesh.clone(),
                handles.piece_base_mesh.clone(),
            )
        } else {
            (
                gfx.meshes
                    .add(Cuboid::new(state.cell_size * 0.88, 0.48, state.cell_size * 0.88)),
                gfx.meshes
                    .add(Cuboid::new(state.cell_size * 0.52, 0.28, state.cell_size * 0.52)),
                gfx.meshes
                    .add(Cuboid::new(state.cell_size * 0.92, 0.08, state.cell_size * 0.92)),
            )
        };

    let mut center = Vec3::ZERO;
    for &(r, c) in cells {
        state.occupied_by[r as usize][c as usize] = piece_id as i32;
        center += state.cell_to_world(r, c);
    }
    center /= cells.len().max(1) as f32;

    let start_y = if silent { 0.0 } else { 0.75 };
    let piece_entity = commands
        .spawn((
            LevelEntity,
            PieceEntity(piece_id),
            Transform::from_xyz(0.0, start_y, 0.0),
            Visibility::Visible,
        ))
        .with_children(|parent| {
            for &(r, c) in cells {
                let wp = state.cell_to_world(r, c);
                parent.spawn((
                    Mesh3d(base_mesh.clone()),
                    MeshMaterial3d(rim_mat.clone()),
                    Transform::from_xyz(wp.x, 0.05, wp.z),
                ));
                parent.spawn((
                    Mesh3d(core_mesh.clone()),
                    MeshMaterial3d(core_mat.clone()),
                    Transform::from_xyz(wp.x, 0.24, wp.z),
                ));
                parent.spawn((
                    Mesh3d(outer_mesh.clone()),
                    MeshMaterial3d(shell_mat.clone()),
                    Transform::from_xyz(wp.x, 0.28, wp.z),
                ));
            }
        })
        .id();

    state.placed_pieces.push(PlacedPieceData {
        id: piece_id,
        entity: piece_entity,
        cells: cells.to_vec(),
        color_index,
        shell_materials: vec![shell_mat],
        spawn_time: state.clock_time,
    });

    center
}

#[allow(clippy::too_many_arguments)]
fn complete_piece_placement(
    commands: &mut Commands,
    state: &mut GameState,
    handles: &SceneHandles,
    assets: &GameAssets,
    gfx: &mut GameplayRenderAssets,
    next_screen: &mut ResMut<NextState<ScreenState>>,
    ev: &mut GameplayEvents,
    cells: &[CellCoord],
    color_index: usize,
) {
    let pal = NEON_PALETTE[color_index % NEON_PALETTE.len()];
    let center = spawn_crystal_piece_internal(
        commands,
        state,
        handles,
        gfx,
        cells,
        color_index,
        false,
    );

    if state.clock_time - state.last_place_time < 4.5 {
        state.combo_count += 1;
    } else {
        state.combo_count = 1;
    }
    state.last_place_time = state.clock_time;

    if let Some(bm_h) = &handles.holo_board_mat {
        if let Some(bm) = gfx.board_mats.get_mut(bm_h) {
            let span = state.level_cfg.grid_size as f32 * state.cell_size;
            bm.uniforms.cursor_and_shock.z = (center.x + span * 0.5) / span;
            bm.uniforms.cursor_and_shock.w = (center.z + span * 0.5) / span;
            bm.uniforms.params.w = 0.0;
            bm.uniforms.shock_color = hex_to_linear_vec4(pal.hex, 1.0);
        }
    }

    ev.sparks.send(SpawnSparksEvent {
        origin: center,
        color_hex: pal.hex,
        count: 22,
        speed: 3.2,
    });
    ev.sfx.send(SfxEvent {
        kind: SfxKind::Place,
        pitch: 0.95 + state.combo_count.min(6) as f32 * 0.06,
        volume: 0.7,
        cooldown_ms: 30.0,
    });
    trigger_haptics(15);
    state.shake_intensity = state.shake_intensity.max(0.07);
    state.hitstop_timer = 0.025;

    if state.combo_count >= 2 {
        ev.callout.send(CalloutEvent {
            text: format!("COMBO x{}!", state.combo_count),
            color: hex_to_color(pal.hex),
        });
    }

    if state.filled_cells() == state.total_cells() {
        state.ai_enabled = false;
        let stars = if state.level_elapsed <= state.level_cfg.par_time_sec {
            3
        } else if state.level_elapsed <= state.level_cfg.par_time_sec * 1.6 {
            2
        } else {
            1
        };
        state.earned_stars = stars;

        if !state.ai_used_in_level {
            let lvl = state.level_cfg.level;
            let prev = state.save.stars_by_level.get(&lvl).copied().unwrap_or(0);
            if stars > prev {
                state.save.stars_by_level.insert(lvl, stars);
            }
            state.save.wisdom += state.level_cfg.wisdom_reward;
            state.save.chest_progress = (state.save.chest_progress + 1) % 5;
            if lvl >= state.save.highest_unlocked && lvl < 100 {
                state.save.highest_unlocked = lvl + 1;
            }
            save_progress(&state.save);
        }

        for i in 0..stars as usize {
            let x = (i as f32 - (stars as f32 - 1.0) * 0.5) * 1.45;
            let base_y = if i == 1 && stars == 3 { 2.15 } else { 1.75 };
            let scale = if i == 1 && stars == 3 { 1.15 } else { 0.92 };
            commands.spawn((
                LevelEntity,
                VictoryStarEntity { index: i, base_y },
                SceneRoot(assets.star_scene.clone()),
                Transform::from_xyz(x, base_y, 0.0).with_scale(Vec3::splat(scale)),
            ));
        }

        ev.sfx.send(SfxEvent {
            kind: SfxKind::Victory,
            pitch: 1.0,
            volume: 0.85,
            cooldown_ms: 100.0,
        });
        trigger_haptics(45);
        ev.victory_burst.send(SpawnVictoryBurstEvent {
            center: Vec3::new(0.0, 0.4, 0.0),
        });
        if state.level_cfg.level == 100
            && !state.save.has_seen_cutscene(CutsceneId::PrismRestored.key())
        {
            ev.cutscene.send(PlayCutsceneEvent {
                id: CutsceneId::PrismRestored,
                after: CutsceneAfter::Victory,
                mark_seen: true,
            });
        } else {
            next_screen.set(ScreenState::Victory);
        }
    }

    state.ui_dirty = true;
}

fn smash_piece_internal(
    commands: &mut Commands,
    state: &mut GameState,
    handles: &SceneHandles,
    gfx: &mut GameplayRenderAssets,
    ev: &mut GameplayEvents,
    piece_id: u32,
) {
    if state.smash_charges == 0 {
        ev.callout.send(CalloutEvent {
            text: "NO SMASH LEFT".into(),
            color: hex_to_color(0xff4d6d),
        });
        state.smash_mode = false;
        state.ui_dirty = true;
        return;
    }

    let Some(idx) = state.placed_pieces.iter().position(|p| p.id == piece_id) else {
        return;
    };
    let piece = state.placed_pieces.remove(idx);
    let pal = NEON_PALETTE[piece.color_index % NEON_PALETTE.len()];

    let mut center = Vec3::ZERO;
    for &(r, c) in &piece.cells {
        state.occupied_by[r as usize][c as usize] = -1;
        let wp = state.cell_to_world(r, c);
        center += wp;
        ev.shatter.send(SpawnShatterEvent {
            origin: wp,
            color_hex: pal.hex,
            count: 12,
        });
    }
    center /= piece.cells.len().max(1) as f32;

    commands.entity(piece.entity).despawn_recursive();
    state.smash_charges -= 1;
    state.smash_mode = false;

    for p in &state.placed_pieces {
        for mh in &p.shell_materials {
            if let Some(m) = gfx.crystal_mats.get_mut(mh) {
                m.uniforms.fx_params.z = 0.0;
            }
        }
    }

    if let Some(bm_h) = &handles.holo_board_mat {
        if let Some(bm) = gfx.board_mats.get_mut(bm_h) {
            let span = state.level_cfg.grid_size as f32 * state.cell_size;
            bm.uniforms.cursor_and_shock.z = (center.x + span * 0.5) / span;
            bm.uniforms.cursor_and_shock.w = (center.z + span * 0.5) / span;
            bm.uniforms.params.w = 0.0;
            bm.uniforms.shock_color = hex_to_linear_vec4(0xffb824, 1.0);
        }
    }

    ev.sfx.send(SfxEvent {
        kind: SfxKind::Shatter,
        pitch: 1.0,
        volume: 0.78,
        cooldown_ms: 40.0,
    });
    trigger_haptics(30);
    state.shake_intensity = 0.24;
    state.hitstop_timer = 0.04;
    ev.callout.send(CalloutEvent {
        text: "SMASH!".into(),
        color: hex_to_color(0xffb824),
    });
    state.ui_dirty = true;
}

fn perform_undo_internal(
    commands: &mut Commands,
    state: &mut GameState,
    ev: &mut GameplayEvents,
) {
    let Some(last) = state.placed_pieces.pop() else {
        return;
    };
    let pal = NEON_PALETTE[last.color_index % NEON_PALETTE.len()];
    for &(r, c) in &last.cells {
        state.occupied_by[r as usize][c as usize] = -1;
        ev.sparks.send(SpawnSparksEvent {
            origin: state.cell_to_world(r, c),
            color_hex: pal.hex,
            count: 8,
            speed: 2.2,
        });
    }
    commands.entity(last.entity).despawn_recursive();
    state.smash_mode = false;
    ev.sfx.send(SfxEvent {
        kind: SfxKind::Tick,
        pitch: 0.75,
        volume: 0.65,
        cooldown_ms: 30.0,
    });
    state.ui_dirty = true;
}

fn rebuild_preview_and_ribbon(
    commands: &mut Commands,
    state: &GameState,
    handles: &SceneHandles,
    gfx: &mut GameplayRenderAssets,
    preview_q: &Query<Entity, With<PreviewEntity>>,
    ribbon_vis_q: &mut Query<&mut Visibility>,
) {
    clear_entities(commands, preview_q);

    let is_valid = match_allowed_shape(
        &state.traced_cells,
        &state.level_cfg.allowed_shape_ids,
        &state.laser_set,
    )
    .is_some();

    if !state.traced_cells.is_empty() {
        let color_hex = if is_valid { 0x3dff5e } else { 0x00f0ff };
        let ghost_mat = gfx.ghost_mats.add(HoloGhostMaterial {
            uniforms: HoloGhostUniforms {
                color: hex_to_linear_vec4(color_hex, 1.0),
                params: Vec4::new(state.clock_time, if is_valid { 0.92 } else { 0.72 }, 0.0, 0.0),
            },
        });
        let box_mesh = gfx
            .meshes
            .add(Cuboid::new(state.cell_size * 0.88, 0.42, state.cell_size * 0.88));
        for &(r, c) in &state.traced_cells {
            let wp = state.cell_to_world(r, c);
            commands.spawn((
                LevelEntity,
                PreviewEntity,
                Mesh3d(box_mesh.clone()),
                MeshMaterial3d(ghost_mat.clone()),
                Transform::from_xyz(wp.x, 0.22, wp.z),
            ));
        }
    }

    if let Some(rm) = gfx.ribbon_mats.get_mut(&handles.ribbon_mat) {
        rm.uniforms.params.y = if is_valid { 1.0 } else { 0.0 };
    }

    if state.ribbon_points.len() >= 2 {
        let mut pts = Vec::new();
        for w in state.ribbon_points.windows(2) {
            for s in 0..8 {
                let t = s as f32 / 8.0;
                pts.push(w[0].lerp(w[1], t));
            }
        }
        pts.push(*state.ribbon_points.last().unwrap());

        let width = 0.34f32;
        let mut positions: Vec<[f32; 3]> = Vec::with_capacity(pts.len() * 2);
        let mut normals: Vec<[f32; 3]> = Vec::with_capacity(pts.len() * 2);
        let mut uvs: Vec<[f32; 2]> = Vec::with_capacity(pts.len() * 2);
        let mut indices: Vec<u32> = Vec::with_capacity((pts.len() - 1) * 6);

        for i in 0..pts.len() {
            let p = pts[i];
            let next = pts[(i + 1).min(pts.len() - 1)];
            let prev = pts[i.saturating_sub(1)];
            let tangent = (next - prev).normalize_or_zero();
            let side = Vec3::new(-tangent.z, 0.0, tangent.x).normalize_or_zero() * (width * 0.5);

            positions.push([p.x - side.x, p.y + 0.04, p.z - side.z]);
            positions.push([p.x + side.x, p.y + 0.04, p.z + side.z]);
            normals.push([0.0, 1.0, 0.0]);
            normals.push([0.0, 1.0, 0.0]);

            let u = i as f32 / (pts.len() - 1).max(1) as f32;
            uvs.push([u, 0.0]);
            uvs.push([u, 1.0]);

            if i + 1 < pts.len() {
                let b = (i * 2) as u32;
                indices.extend_from_slice(&[b, b + 1, b + 2, b + 1, b + 3, b + 2]);
            }
        }

        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
        );
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
        mesh.insert_indices(Indices::U32(indices));

        if let Some(existing) = gfx.meshes.get_mut(&handles.ribbon_mesh) {
            *existing = mesh;
        }
        if let Some(re) = handles.ribbon_entity {
            if let Ok(mut vis) = ribbon_vis_q.get_mut(re) {
                *vis = Visibility::Visible;
            }
        }
    } else if let Some(re) = handles.ribbon_entity {
        if let Ok(mut vis) = ribbon_vis_q.get_mut(re) {
            *vis = Visibility::Hidden;
        }
    }
}
