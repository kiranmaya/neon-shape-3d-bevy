use bevy::prelude::*;

use crate::levels::get_shape_def;
use crate::state::GameActionEvent;

#[derive(Component)]
pub struct UiActionButton(pub GameActionEvent);

#[derive(Component, Clone, Copy)]
pub struct GlassButtonStyle {
    pub normal: Color,
    pub hover: Color,
    pub pressed: Color,
}

impl GlassButtonStyle {
    pub fn subtle() -> Self {
        Self {
            normal: Color::srgba(0.08, 0.12, 0.23, 0.50),
            hover: Color::srgba(0.14, 0.22, 0.38, 0.66),
            pressed: Color::srgba(0.20, 0.36, 0.56, 0.78),
        }
    }

    pub fn tinted(accent: Color) -> Self {
        let lin = accent.to_linear();
        Self {
            normal: Color::srgba(
                0.05 + lin.red * 0.10,
                0.08 + lin.green * 0.10,
                0.18 + lin.blue * 0.10,
                0.56,
            ),
            hover: Color::srgba(
                0.08 + lin.red * 0.18,
                0.12 + lin.green * 0.18,
                0.24 + lin.blue * 0.18,
                0.70,
            ),
            pressed: Color::srgba(
                0.12 + lin.red * 0.28,
                0.18 + lin.green * 0.28,
                0.32 + lin.blue * 0.28,
                0.82,
            ),
        }
    }

    pub fn primary() -> Self {
        Self {
            normal: Color::srgba(0.04, 0.44, 0.54, 0.68),
            hover: Color::srgba(0.06, 0.56, 0.68, 0.78),
            pressed: Color::srgba(0.10, 0.68, 0.80, 0.88),
        }
    }
}

pub fn glass_card_bg() -> Color {
    Color::srgba(0.055, 0.082, 0.165, 0.54)
}

pub fn glass_hairline() -> Color {
    Color::srgba(0.78, 0.92, 1.0, 0.18)
}

pub fn glass_accent_border(accent: Color, alpha: f32) -> Color {
    accent.with_alpha(alpha)
}

pub fn spawn_glass_pill(
    parent: &mut ChildBuilder,
    label: &str,
    action: GameActionEvent,
    accent: Color,
    active: bool,
) {
    let style = if active {
        GlassButtonStyle::tinted(accent)
    } else {
        GlassButtonStyle::subtle()
    };
    let border_alpha = if active { 0.72 } else { 0.30 };
    parent
        .spawn((
            Button,
            UiActionButton(action),
            style,
            Node {
                padding: UiRect::axes(Val::Px(11.0), Val::Px(6.0)),
                border: UiRect::all(Val::Px(1.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(style.normal),
            BorderColor(glass_accent_border(accent, border_alpha)),
            BorderRadius::all(Val::Px(999.0)),
        ))
        .with_children(|b| {
            b.spawn((
                Text::new(label),
                TextFont {
                    font_size: 12.0,
                    ..default()
                },
                TextColor(if active {
                    Color::WHITE
                } else {
                    accent.with_alpha(0.92)
                }),
            ));
        });
}

pub fn spawn_glass_dock_button(
    parent: &mut ChildBuilder,
    label: &str,
    action: GameActionEvent,
    accent: Color,
    active: bool,
) {
    let style = if active {
        GlassButtonStyle::tinted(accent)
    } else {
        GlassButtonStyle::subtle()
    };
    let border_alpha = if active { 0.82 } else { 0.34 };
    parent
        .spawn((
            Button,
            UiActionButton(action),
            style,
            Node {
                padding: UiRect::axes(Val::Px(16.0), Val::Px(10.0)),
                border: UiRect::all(Val::Px(1.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(style.normal),
            BorderColor(glass_accent_border(accent, border_alpha)),
            BorderRadius::all(Val::Px(999.0)),
        ))
        .with_children(|b| {
            b.spawn((
                Text::new(label),
                TextFont {
                    font_size: 13.0,
                    ..default()
                },
                TextColor(if active {
                    Color::WHITE
                } else {
                    Color::srgba(0.92, 0.96, 1.0, 0.94)
                }),
            ));
        });
}

pub fn spawn_glass_cta(
    parent: &mut ChildBuilder,
    label: &str,
    action: GameActionEvent,
    width: f32,
    height: f32,
    font_size: f32,
) {
    let style = GlassButtonStyle::primary();
    parent
        .spawn((
            Button,
            UiActionButton(action),
            style,
            Node {
                width: Val::Px(width),
                height: Val::Px(height),
                border: UiRect::all(Val::Px(1.2)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(style.normal),
            BorderColor(Color::srgba(0.45, 0.96, 1.0, 0.68)),
            BorderRadius::all(Val::Px(999.0)),
        ))
        .with_children(|b| {
            b.spawn((
                Text::new(label),
                TextFont {
                    font_size,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        });
}

pub fn spawn_shape_mini_chip(parent: &mut ChildBuilder, shape_id: &str) {
    let Some(def) = get_shape_def(shape_id) else {
        return;
    };
    let max_r = def.cells.iter().map(|&(r, _)| r).max().unwrap_or(0);
    let max_c = def.cells.iter().map(|&(_, c)| c).max().unwrap_or(0);
    let cell_px = 7.5;

    parent
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(2.0),
                padding: UiRect::axes(Val::Px(6.0), Val::Px(5.0)),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.10, 0.16, 0.30, 0.42)),
            BorderColor(Color::srgba(0.60, 0.90, 1.0, 0.18)),
            BorderRadius::all(Val::Px(8.0)),
        ))
        .with_children(|grid| {
            for r in 0..=max_r {
                grid.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(2.0),
                    ..default()
                })
                .with_children(|row| {
                    for c in 0..=max_c {
                        let filled = def.cells.contains(&(r, c));
                        row.spawn((
                            Node {
                                width: Val::Px(cell_px),
                                height: Val::Px(cell_px),
                                ..default()
                            },
                            BackgroundColor(if filled {
                                Color::srgba(0.32, 0.92, 1.0, 0.92)
                            } else {
                                Color::NONE
                            }),
                            BorderRadius::all(Val::Px(2.0)),
                        ));
                    }
                });
            }
        });
}
