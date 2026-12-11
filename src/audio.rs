use bevy::audio::Volume;
use bevy::prelude::*;
use std::collections::HashMap;

use crate::state::{GameAssets, GameState, SfxEvent, SfxKind};

pub struct NeonAudioPlugin;

impl Plugin for NeonAudioPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AudioCooldowns>()
            .add_systems(Update, handle_sfx_events);
    }
}

#[derive(Resource, Default)]
struct AudioCooldowns {
    last_played_sec: HashMap<SfxKind, f32>,
    jitter_counter: u32,
}

fn handle_sfx_events(
    mut commands: Commands,
    mut events: EventReader<SfxEvent>,
    mut cooldowns: ResMut<AudioCooldowns>,
    assets: Res<GameAssets>,
    state: Res<GameState>,
) {
    if state.save.muted {
        events.clear();
        return;
    }

    let now = state.clock_time;
    for ev in events.read() {
        let min_gap = ev.cooldown_ms * 0.001;
        if let Some(&prev) = cooldowns.last_played_sec.get(&ev.kind) {
            if now - prev < min_gap {
                continue;
            }
        }
        cooldowns.last_played_sec.insert(ev.kind, now);

        // Deterministic lightweight pitch jitter (0.96 .. 1.04)
        cooldowns.jitter_counter = cooldowns.jitter_counter.wrapping_add(1);
        let h = ((cooldowns.jitter_counter.wrapping_mul(2654435761)) >> 24) as f32 / 255.0;
        let jitter = 0.96 + h * 0.08;

        let source = match ev.kind {
            SfxKind::Tick => assets.sfx_tick.clone(),
            SfxKind::Place => assets.sfx_place.clone(),
            SfxKind::Shatter => assets.sfx_shatter.clone(),
            SfxKind::Laser => assets.sfx_laser.clone(),
            SfxKind::Victory => assets.sfx_victory.clone(),
        };

        commands.spawn((
            AudioPlayer::new(source),
            PlaybackSettings::DESPAWN
                .with_speed((ev.pitch * jitter).clamp(0.5, 2.2))
                .with_volume(Volume::new(ev.volume.clamp(0.0, 1.0))),
        ));
    }
}
