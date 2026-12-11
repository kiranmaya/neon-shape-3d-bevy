use bevy::prelude::*;
use std::collections::HashSet;

use crate::levels::{CellCoord, LevelCache, LevelConfig};
use crate::materials::CrystalShellMaterial;
use crate::save::ProgressSave;

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ScreenState {
    #[default]
    Title,
    Play,
    Levels,
    Victory,
    Cutscene,
    StoryArchive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum QualityTier {
    #[default]
    High,
    Balanced,
    Battery,
}

impl QualityTier {
    pub fn next(self) -> Self {
        match self {
            QualityTier::High => QualityTier::Balanced,
            QualityTier::Balanced => QualityTier::Battery,
            QualityTier::Battery => QualityTier::High,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            QualityTier::High => "GFX: HIGH",
            QualityTier::Balanced => "GFX: BALANCED",
            QualityTier::Battery => "GFX: BATTERY",
        }
    }

    pub fn shard_multiplier(self) -> f32 {
        match self {
            QualityTier::High => 1.0,
            QualityTier::Balanced => {
                if cfg!(target_os = "android") {
                    0.6
                } else {
                    0.7
                }
            }
            QualityTier::Battery => 0.45,
        }
    }

    pub fn msaa(self) -> Msaa {
        if cfg!(target_os = "android") {
            // Tile-based mobile GPUs (e.g. Adreno 612) stall heavily on MSAA GMEM resolves
            Msaa::Off
        } else {
            match self {
                QualityTier::High => Msaa::Sample4,
                QualityTier::Balanced => Msaa::Sample2,
                QualityTier::Battery => Msaa::Off,
            }
        }
    }

    pub fn uses_hdr(self) -> bool {
        if cfg!(target_os = "android") {
            false
        } else {
            !matches!(self, QualityTier::Battery)
        }
    }

    pub fn uses_shadows(self) -> bool {
        if cfg!(target_os = "android") {
            false
        } else {
            !matches!(self, QualityTier::Battery)
        }
    }

    pub fn bloom_intensity(self) -> Option<f32> {
        if cfg!(target_os = "android") {
            None
        } else {
            match self {
                QualityTier::High => Some(0.24),
                QualityTier::Balanced => Some(0.18),
                QualityTier::Battery => None,
            }
        }
    }

    pub fn render_scale(self) -> f32 {
        if cfg!(target_os = "android") {
            match self {
                QualityTier::High => 0.62,
                QualityTier::Balanced => 0.48,
                QualityTier::Battery => 0.36,
            }
        } else {
            1.0
        }
    }
}

#[derive(Clone, Copy)]
pub struct NeonColor {
    pub hex: u32,
    pub core: u32,
}

pub const NEON_PALETTE: [NeonColor; 5] = [
    NeonColor { hex: 0x00d9ff, core: 0x8cf7ff }, // Cyan
    NeonColor { hex: 0xff1ec8, core: 0xff9ae8 }, // Magenta
    NeonColor { hex: 0x1ee858, core: 0x9bffb8 }, // Emerald
    NeonColor { hex: 0xffa614, core: 0xffe48c }, // Gold
    NeonColor { hex: 0x9438ff, core: 0xd6a6ff }, // Violet
];

#[derive(Clone, Copy)]
pub struct BiomeTheme {
    pub bg_top: u32,
    pub bg_mid: u32,
    pub bg_glow: u32,
    pub grid_a: u32,
    pub grid_b: u32,
}

pub const BIOME_THEMES: [BiomeTheme; 4] = [
    BiomeTheme { bg_top: 0x030510, bg_mid: 0x090822, bg_glow: 0x20104a, grid_a: 0x00d4ff, grid_b: 0x8f2eff },
    BiomeTheme { bg_top: 0x09040e, bg_mid: 0x19091c, bg_glow: 0x421418, grid_a: 0xffa820, grid_b: 0xff2480 },
    BiomeTheme { bg_top: 0x030a10, bg_mid: 0x061b22, bg_glow: 0x083832, grid_a: 0x22f07e, grid_b: 0x00bfff },
    BiomeTheme { bg_top: 0x070412, bg_mid: 0x15082e, bg_glow: 0x3a0f60, grid_a: 0xc24dff, grid_b: 0x00d8ff },
];

pub fn hex_to_linear_vec4(hex: u32, alpha: f32) -> Vec4 {
    let r = ((hex >> 16) & 0xff) as f32 / 255.0;
    let g = ((hex >> 8) & 0xff) as f32 / 255.0;
    let b = (hex & 0xff) as f32 / 255.0;
    let lin = LinearRgba::from(Color::srgb(r, g, b));
    Vec4::new(lin.red, lin.green, lin.blue, alpha)
}

pub fn hex_to_color(hex: u32) -> Color {
    let r = ((hex >> 16) & 0xff) as f32 / 255.0;
    let g = ((hex >> 8) & 0xff) as f32 / 255.0;
    let b = (hex & 0xff) as f32 / 255.0;
    Color::srgb(r, g, b)
}

#[derive(Resource)]
pub struct GameAssets {
    pub crystal_scene: Handle<Scene>,
    pub emitter_scene: Handle<Scene>,
    pub corner_scene: Handle<Scene>,
    pub star_scene: Handle<Scene>,
    pub sfx_tick: Handle<AudioSource>,
    pub sfx_place: Handle<AudioSource>,
    pub sfx_shatter: Handle<AudioSource>,
    pub sfx_laser: Handle<AudioSource>,
    pub sfx_victory: Handle<AudioSource>,
    pub ui_title_logo: Handle<Image>,
    pub cutscene_images: Vec<Handle<Image>>,
}

#[derive(Clone)]
pub struct PlacedPieceData {
    pub id: u32,
    pub entity: Entity,
    pub cells: Vec<CellCoord>,
    pub color_index: usize,
    pub shell_materials: Vec<Handle<CrystalShellMaterial>>,
    pub spawn_time: f32,
}

#[derive(Resource)]
pub struct GameState {
    pub level_cache: LevelCache,
    pub level_cfg: LevelConfig,
    pub cell_size: f32,
    pub laser_set: HashSet<(i32, i32, i32, i32)>,
    pub occupied_by: Vec<Vec<i32>>,
    pub placed_pieces: Vec<PlacedPieceData>,
    pub next_piece_id: u32,

    // Interactive drawing state
    pub is_drawing: bool,
    pub traced_cells: Vec<CellCoord>,
    pub traced_set: HashSet<CellCoord>,
    pub ribbon_points: Vec<Vec3>,
    pub hovered_cell: Option<CellCoord>,
    pub active_touch_id: Option<u64>,

    // Boosters & mechanics
    pub smash_mode: bool,
    pub smash_charges: u32,
    pub hint_charges: u32,
    pub level_elapsed: f32,
    pub combo_count: u32,
    pub last_place_time: f32,
    pub earned_stars: u32,
    pub save: ProgressSave,

    // Autonomous AI Auto-Play
    pub ai_enabled: bool,
    pub ai_step_timer: f32,
    pub ai_current_piece_cells: Vec<CellCoord>,
    pub ai_trace_index: usize,
    pub ai_used_in_level: bool,

    // Juice, camera & performance
    pub clock_time: f32,
    pub hitstop_timer: f32,
    pub shake_intensity: f32,
    pub camera_yaw: f32,
    pub camera_target_yaw: f32,
    pub camera_pitch_offset: f32,
    pub orbit_active: bool,
    pub orbit_last_pos: Option<Vec2>,
    pub laser_spark_timer: f32,
    pub quality: QualityTier,
    pub show_perf_hud: bool,
    pub smoothed_fps: f32,
    pub ui_dirty: bool,
}

impl GameState {
    pub fn new(save: ProgressSave) -> Self {
        let mut level_cache = LevelCache::default();
        let level_cfg = level_cache.get(1);
        let n = level_cfg.grid_size;
        let quality = match save.quality_tier {
            1 => QualityTier::Balanced,
            2 => QualityTier::Battery,
            _ => QualityTier::High,
        };
        Self {
            level_cache,
            level_cfg,
            cell_size: 1.04,
            laser_set: HashSet::new(),
            occupied_by: vec![vec![-1; n]; n],
            placed_pieces: Vec::new(),
            next_piece_id: 1,
            is_drawing: false,
            traced_cells: Vec::new(),
            traced_set: HashSet::new(),
            ribbon_points: Vec::new(),
            hovered_cell: None,
            active_touch_id: None,
            smash_mode: false,
            smash_charges: 3,
            hint_charges: 5,
            level_elapsed: 0.0,
            combo_count: 0,
            last_place_time: -10.0,
            earned_stars: 3,
            save,
            ai_enabled: false,
            ai_step_timer: 0.0,
            ai_current_piece_cells: Vec::new(),
            ai_trace_index: 0,
            ai_used_in_level: false,
            clock_time: 0.0,
            hitstop_timer: 0.0,
            shake_intensity: 0.0,
            camera_yaw: 0.0,
            camera_target_yaw: 0.0,
            camera_pitch_offset: 0.0,
            orbit_active: false,
            orbit_last_pos: None,
            laser_spark_timer: 0.0,
            quality,
            show_perf_hud: true,
            smoothed_fps: 60.0,
            ui_dirty: true,
        }
    }

    pub fn cell_to_world(&self, r: i32, c: i32) -> Vec3 {
        let n = self.level_cfg.grid_size as f32;
        let half = (n * self.cell_size) * 0.5;
        Vec3::new(
            -half + (c as f32 + 0.5) * self.cell_size,
            0.02,
            -half + (r as f32 + 0.5) * self.cell_size,
        )
    }

    pub fn world_to_cell(&self, pt: Vec3) -> Option<CellCoord> {
        let n = self.level_cfg.grid_size as i32;
        let half = (n as f32 * self.cell_size) * 0.5;
        let c = ((pt.x + half) / self.cell_size).floor() as i32;
        let r = ((pt.z + half) / self.cell_size).floor() as i32;
        if r < 0 || r >= n || c < 0 || c >= n {
            None
        } else {
            Some((r, c))
        }
    }

    pub fn board_half_extent(&self) -> f32 {
        (self.level_cfg.grid_size as f32 * self.cell_size) * 0.5 + 0.35
    }

    pub fn filled_cells(&self) -> usize {
        self.occupied_by
            .iter()
            .flat_map(|row| row.iter())
            .filter(|&&v| v != -1)
            .count()
    }

    pub fn total_cells(&self) -> usize {
        self.level_cfg.grid_size * self.level_cfg.grid_size
    }
}

#[derive(Event)]
pub struct LoadLevelEvent {
    pub level: u32,
    pub title_demo: bool,
}

#[derive(Event)]
pub struct CalloutEvent {
    pub text: String,
    pub color: Color,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SfxKind {
    Tick,
    Place,
    Shatter,
    Laser,
    Victory,
}

#[derive(Event)]
pub struct SfxEvent {
    pub kind: SfxKind,
    pub pitch: f32,
    pub volume: f32,
    pub cooldown_ms: f32,
}

impl SfxEvent {
    pub fn simple(kind: SfxKind) -> Self {
        Self {
            kind,
            pitch: 1.0,
            volume: 0.65,
            cooldown_ms: 35.0,
        }
    }
}

#[derive(Event)]
pub struct SpawnShatterEvent {
    pub origin: Vec3,
    pub color_hex: u32,
    pub count: usize,
}

#[derive(Event)]
pub struct SpawnSparksEvent {
    pub origin: Vec3,
    pub color_hex: u32,
    pub count: usize,
    pub speed: f32,
}

#[derive(Event)]
pub struct SpawnVictoryBurstEvent {
    pub center: Vec3,
}

#[derive(Event, Clone, Copy, Debug)]
pub enum GameActionEvent {
    Play,
    OpenLevels,
    SelectLevel(u32),
    ToggleSmash,
    Undo,
    Hint,
    Reset,
    ToggleAi,
    ToggleMute,
    NextLevel,
    CycleQuality,
    TogglePerfHud,
    OpenStoryArchive,
    WatchCutscene(crate::story::CutsceneId),
    CutsceneNext,
    CutscenePrev,
    CutsceneSkip,
}
