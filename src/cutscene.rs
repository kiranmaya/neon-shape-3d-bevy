use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::save::save_progress;
use crate::state::{
    hex_to_color, GameActionEvent, GameAssets, GameState, LoadLevelEvent, ScreenState, SfxEvent,
    SfxKind,
};
use crate::story::CutsceneId;
use crate::ui::ScreenUiRoot;
use crate::ui_glass::{
    glass_accent_border, glass_card_bg, glass_hairline, spawn_glass_cta, spawn_glass_pill,
    GlassButtonStyle, UiActionButton,
};

pub struct NeonCutscenePlugin;

impl Plugin for NeonCutscenePlugin {
    fn build(&self, app: &mut App) {
        app.add_event::<PlayCutsceneEvent>()
            .init_resource::<CutsceneRuntime>()
            .add_systems(OnExit(ScreenState::Cutscene), cleanup_cutscene_ui)
            .add_systems(
                Update,
                (
                    handle_play_cutscene_events,
                    rebuild_cutscene_ui,
                    update_cutscene_playback,
                    handle_cutscene_actions,
                ),
            );
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CutsceneAfter {
    LoadLevel(u32),
    Victory,
    StoryArchive,
    Title,
}

impl Default for CutsceneAfter {
    fn default() -> Self {
        Self::LoadLevel(1)
    }
}

#[derive(Event, Clone, Copy, Debug)]
pub struct PlayCutsceneEvent {
    pub id: CutsceneId,
    pub after: CutsceneAfter,
    pub mark_seen: bool,
}

#[derive(Resource)]
pub struct CutsceneRuntime {
    pub active_id: CutsceneId,
    pub slide_index: usize,
    pub slide_elapsed: f32,
    pub after: CutsceneAfter,
    pub needs_rebuild: bool,
    pub typewriter_done: bool,
}

impl Default for CutsceneRuntime {
    fn default() -> Self {
        Self {
            active_id: CutsceneId::Prologue,
            slide_index: 0,
            slide_elapsed: 0.0,
            after: CutsceneAfter::LoadLevel(1),
            needs_rebuild: false,
            typewriter_done: false,
        }
    }
}

#[derive(Component)]
struct CutsceneUiRoot;

#[derive(Component)]
struct CutsceneArtImage {
    zoom_end: f32,
    pan_offset: (f32, f32),
}

#[derive(Component)]
struct CutsceneBodyText;

#[derive(Component)]
struct CutsceneTapAdvance;

const TYPEWRITER_CPS: f32 = 58.0;

fn safe_top_pad() -> f32 {
    if cfg!(target_os = "android") {
        36.0
    } else {
        16.0
    }
}

fn safe_bottom_pad() -> f32 {
    if cfg!(target_os = "android") {
        26.0
    } else {
        18.0
    }
}

fn cleanup_cutscene_ui(mut commands: Commands, q: Query<Entity, With<CutsceneUiRoot>>) {
    for ent in &q {
        commands.entity(ent).despawn_recursive();
    }
}

fn handle_play_cutscene_events(
    mut events: EventReader<PlayCutsceneEvent>,
    mut runtime: ResMut<CutsceneRuntime>,
    mut state: ResMut<GameState>,
    mut next_screen: ResMut<NextState<ScreenState>>,
) {
    let Some(ev) = events.read().last().copied() else {
        return;
    };
    if ev.mark_seen && state.save.mark_cutscene_seen(ev.id.key()) {
        save_progress(&state.save);
    }
    runtime.active_id = ev.id;
    runtime.slide_index = 0;
    runtime.slide_elapsed = 0.0;
    runtime.after = ev.after;
    runtime.needs_rebuild = true;
    runtime.typewriter_done = false;
    state.ui_dirty = true;
    next_screen.set(ScreenState::Cutscene);
}

#[allow(clippy::too_many_arguments)]
fn rebuild_cutscene_ui(
    mut commands: Commands,
    screen: Res<State<ScreenState>>,
    mut runtime: ResMut<CutsceneRuntime>,
    assets: Res<GameAssets>,
    windows: Query<&Window, With<PrimaryWindow>>,
    existing: Query<Entity, With<CutsceneUiRoot>>,
) {
    if *screen.get() != ScreenState::Cutscene {
        return;
    }
    if !runtime.needs_rebuild && !existing.is_empty() {
        return;
    }
    runtime.needs_rebuild = false;

    for ent in &existing {
        commands.entity(ent).despawn_recursive();
    }

    let script = runtime.active_id.script();
    let slide_idx = runtime.slide_index.min(script.slides.len().saturating_sub(1));
    let slide = &script.slides[slide_idx];
    let total_slides = script.slides.len();
    let is_last = slide_idx + 1 >= total_slides;
    let accent = runtime.active_id.accent_color();

    let (win_w, win_h) = windows
        .get_single()
        .map(|w| (w.width(), w.height()))
        .unwrap_or((1280.0, 720.0));

    let max_w = (win_w - 36.0).clamp(260.0, 860.0);
    let max_h = (win_h * 0.44).clamp(160.0, 480.0);
    let (frame_w, frame_h) = if max_w / max_h > 16.0 / 9.0 {
        let h = max_h;
        (h * (16.0 / 9.0), h)
    } else {
        let w = max_w;
        (w, w * (9.0 / 16.0))
    };

    let image_handle = assets
        .cutscene_images
        .get(slide.image_index)
        .cloned()
        .unwrap_or_else(|| assets.ui_title_logo.clone());

    let next_label = if is_last {
        match runtime.after {
            CutsceneAfter::LoadLevel(lvl) => {
                if lvl == 1 {
                    "BEGIN MISSION"
                } else {
                    "ENTER SECTOR"
                }
            }
            CutsceneAfter::Victory => "VIEW VICTORY",
            CutsceneAfter::StoryArchive => "BACK TO ARCHIVE",
            CutsceneAfter::Title => "RETURN",
        }
    } else {
        "NEXT >>"
    };

    commands
        .spawn((
            CutsceneUiRoot,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                padding: UiRect {
                    left: Val::Px(16.0),
                    right: Val::Px(16.0),
                    top: Val::Px(safe_top_pad()),
                    bottom: Val::Px(safe_bottom_pad()),
                },
                ..default()
            },
            BackgroundColor(Color::srgba(0.012, 0.016, 0.044, 0.94)),
            GlobalZIndex(10),
        ))
        .with_children(|root| {
            // Top bar: chapter badge + sector + skip button
            root.spawn(Node {
                width: Val::Percent(100.0),
                max_width: Val::Px(880.0),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|top| {
                top.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(10.0),
                    ..default()
                })
                .with_children(|left| {
                    left.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(12.0), Val::Px(5.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.06, 0.10, 0.22, 0.72)),
                        BorderColor(glass_accent_border(accent, 0.65)),
                        BorderRadius::all(Val::Px(999.0)),
                    ))
                    .with_children(|pill| {
                        pill.spawn((
                            Text::new(runtime.active_id.chapter_code()),
                            TextFont {
                                font_size: 11.0,
                                ..default()
                            },
                            TextColor(accent),
                        ));
                    });

                    left.spawn((
                        Text::new(script.sector_label),
                        TextFont {
                            font_size: 12.0,
                            ..default()
                        },
                        TextColor(Color::srgba(0.82, 0.92, 1.0, 0.85)),
                    ));
                });

                spawn_glass_pill(
                    top,
                    "SKIP >>",
                    GameActionEvent::CutsceneSkip,
                    hex_to_color(0x9beeff),
                    false,
                );
            });

            // Center: 16:9 Widescreen Cutscene Frame with Overflow Clip + Ken Burns Art
            root.spawn((
                Button,
                CutsceneTapAdvance,
                Node {
                    width: Val::Px(frame_w),
                    height: Val::Px(frame_h),
                    border: UiRect::all(Val::Px(1.5)),
                    overflow: Overflow::clip(),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.02, 0.03, 0.08)),
                BorderColor(glass_accent_border(accent, 0.55)),
                BorderRadius::all(Val::Px(18.0)),
            ))
            .with_children(|frame| {
                frame.spawn((
                    CutsceneArtImage {
                        zoom_end: slide.zoom_end,
                        pan_offset: slide.pan_offset,
                    },
                    ImageNode::new(image_handle),
                    Node {
                        width: Val::Px(frame_w),
                        height: Val::Px(frame_h),
                        ..default()
                    },
                    Transform::IDENTITY,
                ));
            });

            // Bottom: Frosted-Glass Narrative Box & Controls
            root.spawn((
                Node {
                    width: Val::Percent(100.0),
                    max_width: Val::Px(880.0),
                    padding: UiRect::axes(Val::Px(20.0), Val::Px(16.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(10.0),
                    ..default()
                },
                BackgroundColor(glass_card_bg()),
                BorderColor(glass_hairline()),
                BorderRadius::all(Val::Px(22.0)),
            ))
            .with_children(|box_node| {
                // Speaker tag + heading + slide indicator
                box_node
                    .spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        flex_wrap: FlexWrap::Wrap,
                        row_gap: Val::Px(6.0),
                        ..default()
                    })
                    .with_children(|hdr| {
                        hdr.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(10.0),
                            flex_wrap: FlexWrap::Wrap,
                            row_gap: Val::Px(4.0),
                            ..default()
                        })
                        .with_children(|titles| {
                            let sp_col = hex_to_color(slide.speaker_hex);
                            titles
                                .spawn((
                                    Node {
                                        padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
                                        border: UiRect::all(Val::Px(1.0)),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.06, 0.09, 0.19, 0.72)),
                                    BorderColor(glass_accent_border(sp_col, 0.55)),
                                    BorderRadius::all(Val::Px(999.0)),
                                ))
                                .with_children(|sp| {
                                    sp.spawn((
                                        Text::new(slide.speaker),
                                        TextFont {
                                            font_size: 11.0,
                                            ..default()
                                        },
                                        TextColor(sp_col),
                                    ));
                                });

                            titles.spawn((
                                Text::new(slide.heading),
                                TextFont {
                                    font_size: 16.0,
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                        });

                        // Slide progress dots
                        hdr.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(6.0),
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|dots| {
                            for i in 0..total_slides {
                                let active = i == slide_idx;
                                dots.spawn((
                                    Node {
                                        width: Val::Px(if active { 18.0 } else { 7.0 }),
                                        height: Val::Px(7.0),
                                        ..default()
                                    },
                                    BackgroundColor(if active {
                                        accent
                                    } else {
                                        Color::srgba(0.70, 0.85, 1.0, 0.28)
                                    }),
                                    BorderRadius::all(Val::Px(999.0)),
                                ));
                            }
                        });
                    });

                // Narrative Body Text (typewriter populated in update_cutscene_playback)
                box_node.spawn((
                    CutsceneBodyText,
                    Text::new(""),
                    TextFont {
                        font_size: if win_w < 540.0 { 13.5 } else { 15.0 },
                        ..default()
                    },
                    TextColor(Color::srgba(0.90, 0.95, 1.0, 0.94)),
                ));

                // Navigation Row
                box_node
                    .spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        margin: UiRect::top(Val::Px(4.0)),
                        ..default()
                    })
                    .with_children(|nav| {
                        if slide_idx > 0 {
                            spawn_glass_pill(
                                nav,
                                "<< BACK",
                                GameActionEvent::CutscenePrev,
                                hex_to_color(0x52e5ff),
                                false,
                            );
                        } else {
                            nav.spawn((
                                Text::new(format!("{} / {}", slide_idx + 1, total_slides)),
                                TextFont {
                                    font_size: 12.0,
                                    ..default()
                                },
                                TextColor(Color::srgba(0.68, 0.82, 0.98, 0.68)),
                            ));
                        }

                        spawn_glass_cta(
                            nav,
                            next_label,
                            GameActionEvent::CutsceneNext,
                            188.0,
                            42.0,
                            14.0,
                        );
                    });
            });
        });
}

#[allow(clippy::too_many_arguments)]
fn update_cutscene_playback(
    time: Res<Time>,
    screen: Res<State<ScreenState>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut runtime: ResMut<CutsceneRuntime>,
    mut art_q: Query<(&CutsceneArtImage, &mut Transform)>,
    mut body_q: Query<&mut Text, With<CutsceneBodyText>>,
    tap_q: Query<&Interaction, (Changed<Interaction>, With<CutsceneTapAdvance>)>,
    mut actions: EventWriter<GameActionEvent>,
) {
    if *screen.get() != ScreenState::Cutscene {
        return;
    }

    let dt = time.delta_secs().min(0.05);
    runtime.slide_elapsed += dt;

    let script = runtime.active_id.script();
    let slide_idx = runtime.slide_index.min(script.slides.len().saturating_sub(1));
    let slide = &script.slides[slide_idx];

    // Smooth Ken Burns slow zoom + gentle pan over 10 seconds
    let kb_t = (runtime.slide_elapsed / 10.0).clamp(0.0, 1.0);
    let eased = 1.0 - (1.0 - kb_t) * (1.0 - kb_t);
    for (art, mut tf) in &mut art_q {
        let s = 1.0 + (art.zoom_end - 1.0) * eased;
        tf.scale = Vec3::new(s, s, 1.0);
        tf.translation = Vec3::new(
            art.pan_offset.0 * eased,
            art.pan_offset.1 * eased,
            0.0,
        );
    }

    // Typewriter text reveal
    let full_chars = slide.body.chars().count();
    let shown_chars = if runtime.typewriter_done {
        full_chars
    } else {
        ((runtime.slide_elapsed * TYPEWRITER_CPS) as usize).min(full_chars)
    };
    if shown_chars >= full_chars {
        runtime.typewriter_done = true;
    }
    if let Ok(mut body_txt) = body_q.get_single_mut() {
        let slice: String = slide.body.chars().take(shown_chars).collect();
        if body_txt.0 != slice {
            body_txt.0 = slice;
        }
    }

    // Tap on cutscene image advances
    for interaction in &tap_q {
        if *interaction == Interaction::Pressed {
            actions.send(GameActionEvent::CutsceneNext);
        }
    }

    // Keyboard shortcuts inside cutscene
    if keys.just_pressed(KeyCode::Space)
        || keys.just_pressed(KeyCode::Enter)
        || keys.just_pressed(KeyCode::ArrowRight)
    {
        actions.send(GameActionEvent::CutsceneNext);
    } else if keys.just_pressed(KeyCode::ArrowLeft) {
        actions.send(GameActionEvent::CutscenePrev);
    } else if keys.just_pressed(KeyCode::Escape) {
        actions.send(GameActionEvent::CutsceneSkip);
    }
}

fn finish_cutscene(
    runtime: &CutsceneRuntime,
    state: &mut GameState,
    next_screen: &mut NextState<ScreenState>,
    load_writer: &mut EventWriter<LoadLevelEvent>,
) {
    match runtime.after {
        CutsceneAfter::LoadLevel(lvl) => {
            state.ai_enabled = false;
            next_screen.set(ScreenState::Play);
            load_writer.send(LoadLevelEvent {
                level: lvl,
                title_demo: false,
            });
        }
        CutsceneAfter::Victory => {
            next_screen.set(ScreenState::Victory);
            state.ui_dirty = true;
        }
        CutsceneAfter::StoryArchive => {
            next_screen.set(ScreenState::StoryArchive);
            state.ui_dirty = true;
        }
        CutsceneAfter::Title => {
            next_screen.set(ScreenState::Title);
            state.ui_dirty = true;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn handle_cutscene_actions(
    mut actions: EventReader<GameActionEvent>,
    screen: Res<State<ScreenState>>,
    mut next_screen: ResMut<NextState<ScreenState>>,
    mut state: ResMut<GameState>,
    mut runtime: ResMut<CutsceneRuntime>,
    mut play_writer: EventWriter<PlayCutsceneEvent>,
    mut load_writer: EventWriter<LoadLevelEvent>,
    mut sfx_writer: EventWriter<SfxEvent>,
) {
    for &action in actions.read() {
        match action {
            GameActionEvent::OpenStoryArchive => {
                sfx_writer.send(SfxEvent::simple(SfxKind::Tick));
                if *screen.get() == ScreenState::StoryArchive {
                    next_screen.set(ScreenState::Title);
                } else {
                    next_screen.set(ScreenState::StoryArchive);
                }
                state.ui_dirty = true;
            }
            GameActionEvent::WatchCutscene(id) => {
                sfx_writer.send(SfxEvent {
                    kind: SfxKind::Place,
                    pitch: 1.1,
                    volume: 0.65,
                    cooldown_ms: 35.0,
                });
                play_writer.send(PlayCutsceneEvent {
                    id,
                    after: CutsceneAfter::StoryArchive,
                    mark_seen: true,
                });
            }
            GameActionEvent::CutsceneNext => {
                if *screen.get() != ScreenState::Cutscene {
                    continue;
                }
                if !runtime.typewriter_done {
                    runtime.typewriter_done = true;
                    sfx_writer.send(SfxEvent::simple(SfxKind::Tick));
                    continue;
                }
                let slides_len = runtime.active_id.script().slides.len();
                if runtime.slide_index + 1 < slides_len {
                    runtime.slide_index += 1;
                    runtime.slide_elapsed = 0.0;
                    runtime.typewriter_done = false;
                    runtime.needs_rebuild = true;
                    sfx_writer.send(SfxEvent::simple(SfxKind::Tick));
                } else {
                    sfx_writer.send(SfxEvent {
                        kind: SfxKind::Place,
                        pitch: 1.15,
                        volume: 0.65,
                        cooldown_ms: 35.0,
                    });
                    finish_cutscene(&runtime, &mut state, &mut next_screen, &mut load_writer);
                }
            }
            GameActionEvent::CutscenePrev => {
                if *screen.get() != ScreenState::Cutscene {
                    continue;
                }
                if runtime.slide_index > 0 {
                    runtime.slide_index -= 1;
                    runtime.slide_elapsed = 0.0;
                    runtime.typewriter_done = false;
                    runtime.needs_rebuild = true;
                    sfx_writer.send(SfxEvent::simple(SfxKind::Tick));
                }
            }
            GameActionEvent::CutsceneSkip => {
                if *screen.get() != ScreenState::Cutscene {
                    continue;
                }
                sfx_writer.send(SfxEvent::simple(SfxKind::Tick));
                finish_cutscene(&runtime, &mut state, &mut next_screen, &mut load_writer);
            }
            _ => {}
        }
    }
}

pub fn spawn_story_archive_ui(commands: &mut Commands, state: &GameState, assets: &GameAssets) {
    commands
        .spawn((
            ScreenUiRoot,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect {
                    left: Val::Px(14.0),
                    right: Val::Px(14.0),
                    top: Val::Px(safe_top_pad()),
                    bottom: Val::Px(safe_bottom_pad()),
                },
                ..default()
            },
            BackgroundColor(Color::srgba(0.015, 0.025, 0.065, 0.78)),
        ))
        .with_children(|overlay| {
            overlay
                .spawn((
                    Node {
                        width: Val::Px(520.0),
                        max_width: Val::Percent(96.0),
                        padding: UiRect::all(Val::Px(18.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(10.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.055, 0.085, 0.175, 0.80)),
                    BorderColor(glass_hairline()),
                    BorderRadius::all(Val::Px(24.0)),
                ))
                .with_children(|modal| {
                    modal.spawn((
                        Text::new("PRISM MATRIX CHRONICLES"),
                        TextFont {
                            font_size: 18.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                    modal.spawn((
                        Text::new("Story cutscenes unlock as you advance, or watch any chapter below."),
                        TextFont {
                            font_size: 11.5,
                            ..default()
                        },
                        TextColor(Color::srgba(0.72, 0.88, 1.0, 0.78)),
                    ));

                    for id in CutsceneId::ALL {
                        let script = id.script();
                        let thumb_idx = script.slides[0].image_index;
                        let thumb_handle = assets
                            .cutscene_images
                            .get(thumb_idx)
                            .cloned()
                            .unwrap_or_else(|| assets.ui_title_logo.clone());
                        let accent = id.accent_color();
                        let seen = state.save.has_seen_cutscene(id.key());
                        let unlocked = id == CutsceneId::Prologue
                            || state.save.highest_unlocked >= id.unlock_level()
                            || state.save.stars_by_level.contains_key(&id.unlock_level())
                            || seen;

                        let style = if unlocked {
                            GlassButtonStyle::tinted(accent)
                        } else {
                            GlassButtonStyle::subtle()
                        };

                        modal
                            .spawn((
                                Button,
                                UiActionButton(GameActionEvent::WatchCutscene(id)),
                                style,
                                Node {
                                    width: Val::Percent(100.0),
                                    padding: UiRect::axes(Val::Px(10.0), Val::Px(8.0)),
                                    border: UiRect::all(Val::Px(1.0)),
                                    flex_direction: FlexDirection::Row,
                                    justify_content: JustifyContent::SpaceBetween,
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(10.0),
                                    ..default()
                                },
                                BackgroundColor(style.normal),
                                BorderColor(glass_accent_border(
                                    accent,
                                    if unlocked { 0.55 } else { 0.25 },
                                )),
                                BorderRadius::all(Val::Px(14.0)),
                            ))
                            .with_children(|row| {
                                row.spawn(Node {
                                    flex_direction: FlexDirection::Row,
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(10.0),
                                    ..default()
                                })
                                .with_children(|left| {
                                    left.spawn((
                                        ImageNode::new(thumb_handle),
                                        Node {
                                            width: Val::Px(64.0),
                                            height: Val::Px(36.0),
                                            ..default()
                                        },
                                        BorderRadius::all(Val::Px(8.0)),
                                    ));
                                    left.spawn(Node {
                                        flex_direction: FlexDirection::Column,
                                        row_gap: Val::Px(2.0),
                                        ..default()
                                    })
                                    .with_children(|meta| {
                                        meta.spawn((
                                            Text::new(format!(
                                                "{} • {} — {}",
                                                id.chapter_code(),
                                                id.milestone_label(),
                                                id.title()
                                            )),
                                            TextFont {
                                                font_size: 12.5,
                                                ..default()
                                            },
                                            TextColor(Color::WHITE),
                                        ));
                                        meta.spawn((
                                            Text::new(id.summary()),
                                            TextFont {
                                                font_size: 10.5,
                                                ..default()
                                            },
                                            TextColor(Color::srgba(0.78, 0.88, 1.0, 0.78)),
                                        ));
                                    });
                                });

                                row.spawn((
                                    Text::new(if seen {
                                        "REPLAY"
                                    } else if unlocked {
                                        "WATCH"
                                    } else {
                                        "PREVIEW"
                                    }),
                                    TextFont {
                                        font_size: 11.0,
                                        ..default()
                                    },
                                    TextColor(accent),
                                ));
                            });
                    }

                    modal
                        .spawn(Node {
                            margin: UiRect::top(Val::Px(4.0)),
                            ..default()
                        })
                        .with_children(|foot| {
                            spawn_glass_pill(
                                foot,
                                "CLOSE",
                                GameActionEvent::OpenStoryArchive,
                                hex_to_color(0xff6b9d),
                                true,
                            );
                        });
                });
        });
}
