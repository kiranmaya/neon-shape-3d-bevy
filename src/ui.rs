use bevy::prelude::*;

use crate::state::{
    hex_to_color, CalloutEvent, GameActionEvent, GameAssets, GameState, ScreenState,
};
use crate::ui_glass::{
    glass_accent_border, glass_card_bg, glass_hairline, spawn_glass_cta, spawn_glass_dock_button,
    spawn_glass_pill, spawn_shape_mini_chip, GlassButtonStyle, UiActionButton,
};

pub struct NeonUiPlugin;

impl Plugin for NeonUiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CalloutTimer>()
            .add_systems(Startup, spawn_callout_overlay)
            .add_systems(
                Update,
                (
                    rebuild_screen_ui,
                    update_live_hud_text,
                    handle_ui_buttons,
                    update_callout_toast,
                ),
            );
    }
}

#[derive(Component)]
pub struct ScreenUiRoot;

#[derive(Component)]
struct TimerTextMarker;

#[derive(Component)]
struct FpsTextMarker;

#[derive(Component)]
struct CalloutToastRoot;

#[derive(Component)]
struct CalloutToastText;

#[derive(Resource, Default)]
struct CalloutTimer {
    remaining: f32,
}

fn safe_top_pad() -> f32 {
    if cfg!(target_os = "android") {
        36.0
    } else {
        14.0
    }
}

fn safe_bottom_pad() -> f32 {
    if cfg!(target_os = "android") {
        26.0
    } else {
        16.0
    }
}

fn spawn_callout_overlay(mut commands: Commands) {
    commands
        .spawn((
            CalloutToastRoot,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Percent(18.0),
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            Visibility::Hidden,
            GlobalZIndex(20),
        ))
        .with_children(|parent| {
            parent
                .spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(20.0), Val::Px(9.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.05, 0.08, 0.16, 0.72)),
                    BorderColor(Color::srgba(0.65, 0.92, 1.0, 0.35)),
                    BorderRadius::all(Val::Px(999.0)),
                ))
                .with_children(|pill| {
                    pill.spawn((
                        CalloutToastText,
                        Text::new(""),
                        TextFont {
                            font_size: 16.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });
        });
}

fn update_callout_toast(
    time: Res<Time>,
    mut events: EventReader<CalloutEvent>,
    mut timer: ResMut<CalloutTimer>,
    mut root_q: Query<&mut Visibility, With<CalloutToastRoot>>,
    mut text_q: Query<(&mut Text, &mut TextColor), With<CalloutToastText>>,
) {
    for ev in events.read() {
        timer.remaining = 1.55;
        if let Ok(mut vis) = root_q.get_single_mut() {
            *vis = Visibility::Visible;
        }
        if let Ok((mut txt, mut col)) = text_q.get_single_mut() {
            txt.0 = ev.text.clone();
            col.0 = ev.color;
        }
    }

    if timer.remaining > 0.0 {
        timer.remaining -= time.delta_secs();
        if timer.remaining <= 0.0 {
            if let Ok(mut vis) = root_q.get_single_mut() {
                *vis = Visibility::Hidden;
            }
        }
    }
}

fn format_time(sec: f32) -> String {
    let s = sec.max(0.0) as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

fn update_live_hud_text(
    time: Res<Time>,
    state: Res<GameState>,
    mut fps_timer: Local<f32>,
    mut timer_q: Query<&mut Text, (With<TimerTextMarker>, Without<FpsTextMarker>)>,
    mut fps_q: Query<&mut Text, (With<FpsTextMarker>, Without<TimerTextMarker>)>,
) {
    if let Ok(mut t) = timer_q.get_single_mut() {
        let next = format_time(state.level_elapsed);
        if t.0 != next {
            t.0 = next;
        }
    }

    *fps_timer += time.delta_secs();
    if *fps_timer >= 0.25 {
        *fps_timer = 0.0;
        if let Ok(mut f) = fps_q.get_single_mut() {
            let short_tier = match state.quality {
                crate::state::QualityTier::High => "HIGH",
                crate::state::QualityTier::Balanced => "BAL",
                crate::state::QualityTier::Battery => "LOW",
            };
            let next = format!("{:.0} FPS • {}", state.smoothed_fps, short_tier);
            if f.0 != next {
                f.0 = next;
            }
        }
    }
}

fn handle_ui_buttons(
    mut interactions: Query<
        (&Interaction, &UiActionButton, &GlassButtonStyle, &mut BackgroundColor),
        (Changed<Interaction>, With<Button>),
    >,
    mut actions: EventWriter<GameActionEvent>,
) {
    for (interaction, btn, style, mut bg) in &mut interactions {
        match *interaction {
            Interaction::Pressed => {
                actions.send(btn.0);
                bg.0 = style.pressed;
            }
            Interaction::Hovered => {
                bg.0 = style.hover;
            }
            Interaction::None => {
                bg.0 = style.normal;
            }
        }
    }
}

fn rebuild_screen_ui(
    mut commands: Commands,
    screen: Res<State<ScreenState>>,
    mut state: ResMut<GameState>,
    assets: Res<GameAssets>,
    existing: Query<Entity, With<ScreenUiRoot>>,
    mut last_screen: Local<Option<ScreenState>>,
) {
    let cur = *screen.get();
    if !state.ui_dirty && *last_screen == Some(cur) {
        return;
    }
    *last_screen = Some(cur);
    state.ui_dirty = false;

    for ent in &existing {
        commands.entity(ent).despawn_recursive();
    }

    match cur {
        ScreenState::Title => spawn_title_ui(&mut commands, &state, &assets),
        ScreenState::Play => spawn_play_hud(&mut commands, &state),
        ScreenState::Levels => spawn_levels_modal(&mut commands, &state),
        ScreenState::Victory => spawn_victory_modal(&mut commands, &state),
        ScreenState::Cutscene => {}
        ScreenState::StoryArchive => {
            crate::cutscene::spawn_story_archive_ui(&mut commands, &state, &assets);
        }
    }
}

fn spawn_title_ui(commands: &mut Commands, state: &GameState, assets: &GameAssets) {
    commands
        .spawn((
            ScreenUiRoot,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                padding: UiRect {
                    left: Val::Px(20.0),
                    right: Val::Px(20.0),
                    top: Val::Px(safe_top_pad() + 18.0),
                    bottom: Val::Px(safe_bottom_pad() + 16.0),
                },
                ..default()
            },
        ))
        .with_children(|root| {
            // Minimal floating emblem + subtle glass subtitle chip
            root.spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(6.0),
                ..default()
            })
            .with_children(|top| {
                top.spawn((
                    ImageNode::new(assets.ui_title_logo.clone()),
                    Node {
                        width: Val::Px(300.0),
                        height: Val::Px(116.0),
                        margin: UiRect::bottom(Val::Px(-30.0)),
                        ..default()
                    },
                ));
                top.spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(14.0), Val::Px(5.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BackgroundColor(glass_card_bg()),
                    BorderColor(glass_hairline()),
                    BorderRadius::all(Val::Px(999.0)),
                ))
                .with_children(|chip| {
                    chip.spawn((
                        Text::new("CRYSTAL POLYOMINO PUZZLE"),
                        TextFont {
                            font_size: 11.0,
                            ..default()
                        },
                        TextColor(Color::srgba(0.75, 0.94, 1.0, 0.88)),
                    ));
                });
            });

            // Frosted Glass Action Card
            root.spawn((
                Node {
                    width: Val::Px(320.0),
                    max_width: Val::Percent(92.0),
                    padding: UiRect::axes(Val::Px(20.0), Val::Px(18.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(12.0),
                    ..default()
                },
                BackgroundColor(glass_card_bg()),
                BorderColor(glass_hairline()),
                BorderRadius::all(Val::Px(24.0)),
            ))
            .with_children(|card| {
                spawn_glass_cta(card, "PLAY", GameActionEvent::Play, 224.0, 50.0, 19.0);

                card.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    flex_wrap: FlexWrap::Wrap,
                    justify_content: JustifyContent::Center,
                    column_gap: Val::Px(8.0),
                    row_gap: Val::Px(8.0),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|row| {
                    spawn_glass_pill(
                        row,
                        "100 LEVELS",
                        GameActionEvent::OpenLevels,
                        hex_to_color(0x52e5ff),
                        false,
                    );
                    spawn_glass_pill(
                        row,
                        "STORY",
                        GameActionEvent::OpenStoryArchive,
                        hex_to_color(0xff4fd8),
                        false,
                    );
                    row.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.08, 0.11, 0.20, 0.48)),
                        BorderColor(Color::srgba(1.0, 0.82, 0.30, 0.35)),
                        BorderRadius::all(Val::Px(999.0)),
                    ))
                    .with_children(|w| {
                        w.spawn((
                            Text::new(format!("WISDOM {}", state.save.wisdom)),
                            TextFont {
                                font_size: 12.0,
                                ..default()
                            },
                            TextColor(Color::srgba(1.0, 0.86, 0.42, 0.95)),
                        ));
                    });
                });
            });
        });
}

fn spawn_play_hud(commands: &mut Commands, state: &GameState) {
    commands
        .spawn((
            ScreenUiRoot,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                padding: UiRect {
                    left: Val::Px(14.0),
                    right: Val::Px(14.0),
                    top: Val::Px(safe_top_pad()),
                    bottom: Val::Px(safe_bottom_pad()),
                },
                ..default()
            },
        ))
        .with_children(|root| {
            // TOP STACK: Unified Glass Header Card + Compact Action Pills
            root.spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|top_stack| {
                // Unified Translucent Header Bar
                top_stack
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(glass_card_bg()),
                        BorderColor(glass_hairline()),
                        BorderRadius::all(Val::Px(18.0)),
                    ))
                    .with_children(|hdr| {
                        // Left: Level + Difficulty + Timer + Cells
                        hdr.spawn(Node {
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(3.0),
                            ..default()
                        })
                        .with_children(|left| {
                            left.spawn(Node {
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(8.0),
                                ..default()
                            })
                            .with_children(|row| {
                                row.spawn((
                                    Text::new(format!("LEVEL {}", state.level_cfg.level)),
                                    TextFont {
                                        font_size: 16.0,
                                        ..default()
                                    },
                                    TextColor(Color::WHITE),
                                ));
                                row.spawn((
                                    Text::new(state.level_cfg.difficulty.as_str()),
                                    TextFont {
                                        font_size: 11.0,
                                        ..default()
                                    },
                                    TextColor(Color::srgba(0.42, 0.92, 1.0, 0.90)),
                                ));
                            });

                            left.spawn(Node {
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(10.0),
                                ..default()
                            })
                            .with_children(|sub| {
                                sub.spawn((
                                    TimerTextMarker,
                                    Text::new(format_time(state.level_elapsed)),
                                    TextFont {
                                        font_size: 13.0,
                                        ..default()
                                    },
                                    TextColor(Color::srgba(0.86, 0.92, 1.0, 0.86)),
                                ));
                                sub.spawn((
                                    Text::new(format!(
                                        "{}/{} CELLS",
                                        state.filled_cells(),
                                        state.total_cells()
                                    )),
                                    TextFont {
                                        font_size: 12.0,
                                        ..default()
                                    },
                                    TextColor(Color::srgba(0.56, 0.98, 0.74, 0.90)),
                                ));
                            });
                        });

                        // Right: Inline Allowed Shapes Preview
                        hdr.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(6.0),
                            ..default()
                        })
                        .with_children(|shapes| {
                            for id in &state.level_cfg.allowed_shape_ids {
                                spawn_shape_mini_chip(shapes, id);
                            }
                        });
                    });

                // Compact Glass Utility Strip
                top_stack
                    .spawn(Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|strip| {
                        // Left: Minimal Performance / Quality Toggle Pill
                        if state.show_perf_hud {
                            let short_tier = match state.quality {
                                crate::state::QualityTier::High => "HIGH",
                                crate::state::QualityTier::Balanced => "BAL",
                                crate::state::QualityTier::Battery => "LOW",
                            };
                            let style = GlassButtonStyle::subtle();
                            strip
                                .spawn((
                                    Button,
                                    UiActionButton(GameActionEvent::CycleQuality),
                                    style,
                                    Node {
                                        padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
                                        border: UiRect::all(Val::Px(1.0)),
                                        ..default()
                                    },
                                    BackgroundColor(style.normal),
                                    BorderColor(Color::srgba(0.45, 0.96, 0.68, 0.34)),
                                    BorderRadius::all(Val::Px(999.0)),
                                ))
                                .with_children(|b| {
                                    b.spawn((
                                        FpsTextMarker,
                                        Text::new(format!(
                                            "{:.0} FPS • {}",
                                            state.smoothed_fps, short_tier
                                        )),
                                        TextFont {
                                            font_size: 11.0,
                                            ..default()
                                        },
                                        TextColor(Color::srgba(0.68, 0.98, 0.80, 0.92)),
                                    ));
                                });
                        } else {
                            strip.spawn(Node::default());
                        }

                        // Right: Minimal Action Pills
                        strip
                            .spawn(Node {
                                flex_direction: FlexDirection::Row,
                                column_gap: Val::Px(6.0),
                                align_items: AlignItems::Center,
                                ..default()
                            })
                            .with_children(|actions| {
                                spawn_glass_pill(
                                    actions,
                                    if state.ai_enabled { "AI ON" } else { "AI" },
                                    GameActionEvent::ToggleAi,
                                    if state.ai_enabled {
                                        hex_to_color(0x3dff8b)
                                    } else {
                                        hex_to_color(0xb678ff)
                                    },
                                    state.ai_enabled,
                                );
                                spawn_glass_pill(
                                    actions,
                                    "RESET",
                                    GameActionEvent::Reset,
                                    hex_to_color(0x52e5ff),
                                    false,
                                );
                                spawn_glass_pill(
                                    actions,
                                    "LVLS",
                                    GameActionEvent::OpenLevels,
                                    hex_to_color(0xffcc4d),
                                    false,
                                );
                                spawn_glass_pill(
                                    actions,
                                    if state.save.muted { "MUTE" } else { "SFX" },
                                    GameActionEvent::ToggleMute,
                                    hex_to_color(0x9beeff),
                                    state.save.muted,
                                );
                            });
                    });
            });

            // BOTTOM FLOATING FROSTED-GLASS ACTION DOCK
            root.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::FlexEnd,
                ..default()
            })
            .with_children(|wrap| {
                wrap.spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(10.0), Val::Px(8.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(8.0),
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(glass_card_bg()),
                    BorderColor(glass_hairline()),
                    BorderRadius::all(Val::Px(999.0)),
                ))
                .with_children(|dock| {
                    spawn_glass_dock_button(
                        dock,
                        &format!("SMASH {}", state.smash_charges),
                        GameActionEvent::ToggleSmash,
                        hex_to_color(0xff52a8),
                        state.smash_mode,
                    );
                    spawn_glass_dock_button(
                        dock,
                        "UNDO",
                        GameActionEvent::Undo,
                        hex_to_color(0x52e5ff),
                        false,
                    );
                    spawn_glass_dock_button(
                        dock,
                        &format!("HINT {}", state.hint_charges),
                        GameActionEvent::Hint,
                        hex_to_color(0xffd24d),
                        false,
                    );
                });
            });
        });
}

fn spawn_levels_modal(commands: &mut Commands, state: &GameState) {
    commands
        .spawn((
            ScreenUiRoot,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                padding: UiRect {
                    left: Val::Px(16.0),
                    right: Val::Px(16.0),
                    top: Val::Px(safe_top_pad()),
                    bottom: Val::Px(safe_bottom_pad()),
                },
                ..default()
            },
            BackgroundColor(Color::srgba(0.015, 0.025, 0.065, 0.72)),
        ))
        .with_children(|overlay| {
            overlay
                .spawn((
                    Node {
                        width: Val::Px(420.0),
                        max_width: Val::Percent(96.0),
                        padding: UiRect::all(Val::Px(20.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(14.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.055, 0.085, 0.175, 0.76)),
                    BorderColor(glass_hairline()),
                    BorderRadius::all(Val::Px(24.0)),
                ))
                .with_children(|modal| {
                    modal.spawn((
                        Text::new("SELECT LEVEL"),
                        TextFont {
                            font_size: 18.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));

                    // Level Grid (first 30 quick-pick levels)
                    modal
                        .spawn(Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Row,
                            flex_wrap: FlexWrap::Wrap,
                            justify_content: JustifyContent::Center,
                            row_gap: Val::Px(8.0),
                            column_gap: Val::Px(8.0),
                            ..default()
                        })
                        .with_children(|grid| {
                            for lvl in 1..=30u32 {
                                let stars =
                                    state.save.stars_by_level.get(&lvl).copied().unwrap_or(0);
                                let is_cur = lvl == state.level_cfg.level;
                                let accent = if is_cur {
                                    hex_to_color(0x3dff8b)
                                } else if stars > 0 {
                                    hex_to_color(0xffd24d)
                                } else {
                                    hex_to_color(0x52e5ff)
                                };
                                let style = if is_cur || stars > 0 {
                                    GlassButtonStyle::tinted(accent)
                                } else {
                                    GlassButtonStyle::subtle()
                                };
                                let label = if stars > 0 {
                                    format!("{}\n{}", lvl, "*".repeat(stars as usize))
                                } else {
                                    format!("{}", lvl)
                                };
                                grid.spawn((
                                    Button,
                                    UiActionButton(GameActionEvent::SelectLevel(lvl)),
                                    style,
                                    Node {
                                        width: Val::Px(50.0),
                                        height: Val::Px(44.0),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        border: UiRect::all(Val::Px(1.0)),
                                        ..default()
                                    },
                                    BackgroundColor(style.normal),
                                    BorderColor(glass_accent_border(
                                        accent,
                                        if is_cur { 0.80 } else { 0.28 },
                                    )),
                                    BorderRadius::all(Val::Px(12.0)),
                                ))
                                .with_children(|b| {
                                    b.spawn((
                                        Text::new(label),
                                        TextFont {
                                            font_size: 12.0,
                                            ..default()
                                        },
                                        TextColor(Color::WHITE),
                                    ));
                                });
                            }
                        });

                    // Milestone quick-jump row (40, 60, 80, 100) + Close
                    modal
                        .spawn(Node {
                            flex_direction: FlexDirection::Row,
                            flex_wrap: FlexWrap::Wrap,
                            justify_content: JustifyContent::Center,
                            column_gap: Val::Px(7.0),
                            row_gap: Val::Px(7.0),
                            margin: UiRect::top(Val::Px(4.0)),
                            ..default()
                        })
                        .with_children(|row| {
                            for &jump in &[40u32, 60, 80, 100] {
                                spawn_glass_pill(
                                    row,
                                    &format!("L{}", jump),
                                    GameActionEvent::SelectLevel(jump),
                                    hex_to_color(0xb678ff),
                                    false,
                                );
                            }
                            spawn_glass_pill(
                                row,
                                "STORY",
                                GameActionEvent::OpenStoryArchive,
                                hex_to_color(0xff4fd8),
                                false,
                            );
                            spawn_glass_pill(
                                row,
                                "CLOSE",
                                GameActionEvent::OpenLevels,
                                hex_to_color(0xff6b9d),
                                true,
                            );
                        });
                });
        });
}

fn spawn_victory_modal(commands: &mut Commands, state: &GameState) {
    commands
        .spawn((
            ScreenUiRoot,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::FlexEnd,
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                padding: UiRect::bottom(Val::Px(safe_bottom_pad() + 18.0)),
                ..default()
            },
        ))
        .with_children(|overlay| {
            overlay
                .spawn((
                    Node {
                        width: Val::Px(340.0),
                        max_width: Val::Percent(92.0),
                        padding: UiRect::axes(Val::Px(22.0), Val::Px(20.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(12.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.055, 0.085, 0.175, 0.68)),
                    BorderColor(glass_hairline()),
                    BorderRadius::all(Val::Px(24.0)),
                ))
                .with_children(|modal| {
                    modal.spawn((
                        Text::new(format!("LEVEL {} CLEARED", state.level_cfg.level)),
                        TextFont {
                            font_size: 20.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                    modal.spawn((
                        Text::new(format!(
                            "{}  •  +{} WISDOM  •  {} STARS",
                            format_time(state.level_elapsed),
                            state.level_cfg.wisdom_reward,
                            state.earned_stars
                        )),
                        TextFont {
                            font_size: 13.0,
                            ..default()
                        },
                        TextColor(Color::srgba(1.0, 0.86, 0.42, 0.95)),
                    ));

                    modal
                        .spawn(Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(10.0),
                            align_items: AlignItems::Center,
                            margin: UiRect::top(Val::Px(4.0)),
                            ..default()
                        })
                        .with_children(|row| {
                            spawn_glass_cta(
                                row,
                                "NEXT LEVEL",
                                GameActionEvent::NextLevel,
                                186.0,
                                48.0,
                                16.0,
                            );
                            spawn_glass_pill(
                                row,
                                "LEVELS",
                                GameActionEvent::OpenLevels,
                                hex_to_color(0x52e5ff),
                                false,
                            );
                        });
                });
        });
}
