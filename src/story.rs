use crate::state::hex_to_color;
use bevy::prelude::Color;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CutsceneId {
    Prologue,
    LaserAwakening,
    PentominoStorm,
    SingularityGate,
    PrismRestored,
}

#[derive(Clone, Copy, Debug)]
pub struct CutsceneSlide {
    pub image_index: usize,
    pub speaker: &'static str,
    pub speaker_hex: u32,
    pub heading: &'static str,
    pub body: &'static str,
    pub zoom_end: f32,
    pub pan_offset: (f32, f32),
}

#[derive(Clone, Copy, Debug)]
pub struct CutsceneScript {
    pub id: CutsceneId,
    pub sector_label: &'static str,
    pub slides: &'static [CutsceneSlide],
}

pub const CUTSCENE_IMAGE_PATHS: &[&str] = &[
    "cutscenes/cutscene_01_shattered_prism.webp",
    "cutscenes/cutscene_02_weaver_awakens.webp",
    "cutscenes/cutscene_03_laser_forge.webp",
    "cutscenes/cutscene_04_lattice_resonance.webp",
    "cutscenes/cutscene_05_emerald_nexus.webp",
    "cutscenes/cutscene_06_singularity_gate.webp",
    "cutscenes/cutscene_07_prism_restored.webp",
    "cutscenes/cutscene_08_new_horizon.webp",
];

const PROLOGUE_SLIDES: &[CutsceneSlide] = &[
    CutsceneSlide {
        image_index: 0,
        speaker: "CHRONICLE // ARCHIVE 01",
        speaker_hex: 0x00d9ff,
        heading: "THE FRACTURED PRISM",
        body: "For eons, the Grand Prism Matrix held the five neon spectra in harmonic balance above the Astral Grid. Tonight, a silent resonance wave shattered its core into a hundred drifting sectors.",
        zoom_end: 1.09,
        pan_offset: (-14.0, -6.0),
    },
    CutsceneSlide {
        image_index: 1,
        speaker: "AURA // LATTICE AI",
        speaker_hex: 0xffd24d,
        heading: "AWAKENING THE WEAVER",
        body: "Weaver, your neural console is online. Trace plasma ribbons across the holographic cells to re-forge each polyomino crystal. When the matrix locks, I will illuminate the Golden Ghost path if you call upon me.",
        zoom_end: 1.08,
        pan_offset: (14.0, 5.0),
    },
];

const LASER_AWAKENING_SLIDES: &[CutsceneSlide] = &[
    CutsceneSlide {
        image_index: 2,
        speaker: "AURA // SECTOR 11 ALERT",
        speaker_hex: 0xffa614,
        heading: "THE SOLAR LASER FORGE",
        body: "Ten sectors stabilized—yet deeper inside the Solar Forge, dormant containment pylons have ignited. Molten Golden Laser Walls now slice between grid cells, severing direct routes.",
        zoom_end: 1.09,
        pan_offset: (12.0, -8.0),
    },
    CutsceneSlide {
        image_index: 3,
        speaker: "THE WEAVER",
        speaker_hex: 0xff1ec8,
        heading: "RESONANCE AROUND FIRE",
        body: "No beam can cross a pure crystal lock. I will orbit the 3D board to read the emitter angles, weave shapes around the laser walls, and trigger Smash pulses if a piece falls out of phase.",
        zoom_end: 1.08,
        pan_offset: (-12.0, 6.0),
    },
];

const PENTOMINO_STORM_SLIDES: &[CutsceneSlide] = &[
    CutsceneSlide {
        image_index: 4,
        speaker: "AURA // EMERALD NEXUS",
        speaker_hex: 0x1ee858,
        heading: "THE FIVE-FOLD RESONANCE",
        body: "Welcome to Sector 31, the Emerald Nexus. Simple three-cell shards are no longer enough to anchor these vaults—five-cell Pentominoes now surge through the lattice. Precision will guide the storm.",
        zoom_end: 1.10,
        pan_offset: (10.0, -6.0),
    },
];

const SINGULARITY_GATE_SLIDES: &[CutsceneSlide] = &[
    CutsceneSlide {
        image_index: 5,
        speaker: "CHRONICLE // EVENT HORIZON",
        speaker_hex: 0x9438ff,
        heading: "EDGE OF THE SINGULARITY",
        body: "At Sector 61, the 7x7 Singularity Gate bends light and geometry alike. Forty final matrices stand between total collapse and the Grand Prism's rebirth. Steady your hand, Weaver.",
        zoom_end: 1.10,
        pan_offset: (-12.0, -8.0),
    },
];

const PRISM_RESTORED_SLIDES: &[CutsceneSlide] = &[
    CutsceneSlide {
        image_index: 6,
        speaker: "AURA // MATRIX COMPLETE",
        speaker_hex: 0xffd24d,
        heading: "CROWN OF THE PRISM MATRIX",
        body: "Sector 100 locks into place! All five neon wavelengths—Cyan, Magenta, Emerald, Gold, and Violet—converge in radiant symmetry as the Grand Prism ignites across the cosmos.",
        zoom_end: 1.09,
        pan_offset: (0.0, -10.0),
    },
    CutsceneSlide {
        image_index: 7,
        speaker: "THE WEAVER",
        speaker_hex: 0x00d9ff,
        heading: "A NEW CONSTELLATION",
        body: "The lattice sings in harmony once more. Every star earned, every laser outmaneuvered, every shattered shard has forged a brighter horizon beyond the grid.",
        zoom_end: 1.08,
        pan_offset: (12.0, 6.0),
    },
];

impl CutsceneId {
    pub const ALL: [CutsceneId; 5] = [
        CutsceneId::Prologue,
        CutsceneId::LaserAwakening,
        CutsceneId::PentominoStorm,
        CutsceneId::SingularityGate,
        CutsceneId::PrismRestored,
    ];

    pub fn key(self) -> &'static str {
        match self {
            CutsceneId::Prologue => "prologue",
            CutsceneId::LaserAwakening => "laser_awakening",
            CutsceneId::PentominoStorm => "pentomino_storm",
            CutsceneId::SingularityGate => "singularity_gate",
            CutsceneId::PrismRestored => "prism_restored",
        }
    }

    pub fn chapter_code(self) -> &'static str {
        match self {
            CutsceneId::Prologue => "CHAPTER I",
            CutsceneId::LaserAwakening => "CHAPTER II",
            CutsceneId::PentominoStorm => "CHAPTER III",
            CutsceneId::SingularityGate => "CHAPTER IV",
            CutsceneId::PrismRestored => "EPILOGUE",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            CutsceneId::Prologue => "The Shattered Prism",
            CutsceneId::LaserAwakening => "The Golden Barriers",
            CutsceneId::PentominoStorm => "The Five-Fold Resonance",
            CutsceneId::SingularityGate => "Edge of the Singularity",
            CutsceneId::PrismRestored => "Crown of the Prism Matrix",
        }
    }

    pub fn summary(self) -> &'static str {
        match self {
            CutsceneId::Prologue => "The Grand Prism fractures; Aura awakens the Weaver.",
            CutsceneId::LaserAwakening => "Golden laser walls ignite in the Solar Forge.",
            CutsceneId::PentominoStorm => "Five-cell pentominoes surge through the Emerald Nexus.",
            CutsceneId::SingularityGate => "The 7x7 Singularity Gate awaits near the event horizon.",
            CutsceneId::PrismRestored => "All 100 sectors unite and the Grand Prism shines anew.",
        }
    }

    pub fn milestone_label(self) -> &'static str {
        match self {
            CutsceneId::Prologue => "SECTOR 01",
            CutsceneId::LaserAwakening => "SECTOR 11",
            CutsceneId::PentominoStorm => "SECTOR 31",
            CutsceneId::SingularityGate => "SECTOR 61",
            CutsceneId::PrismRestored => "SECTOR 100",
        }
    }

    pub fn unlock_level(self) -> u32 {
        match self {
            CutsceneId::Prologue => 1,
            CutsceneId::LaserAwakening => 11,
            CutsceneId::PentominoStorm => 31,
            CutsceneId::SingularityGate => 61,
            CutsceneId::PrismRestored => 100,
        }
    }

    pub fn accent_color(self) -> Color {
        hex_to_color(match self {
            CutsceneId::Prologue => 0x00d9ff,
            CutsceneId::LaserAwakening => 0xffa614,
            CutsceneId::PentominoStorm => 0x1ee858,
            CutsceneId::SingularityGate => 0x9438ff,
            CutsceneId::PrismRestored => 0xff1ec8,
        })
    }

    pub fn script(self) -> CutsceneScript {
        match self {
            CutsceneId::Prologue => CutsceneScript {
                id: self,
                sector_label: "SECTOR 01 // ASTRAL VAULT",
                slides: PROLOGUE_SLIDES,
            },
            CutsceneId::LaserAwakening => CutsceneScript {
                id: self,
                sector_label: "SECTOR 11 // SOLAR FORGE",
                slides: LASER_AWAKENING_SLIDES,
            },
            CutsceneId::PentominoStorm => CutsceneScript {
                id: self,
                sector_label: "SECTOR 31 // EMERALD NEXUS",
                slides: PENTOMINO_STORM_SLIDES,
            },
            CutsceneId::SingularityGate => CutsceneScript {
                id: self,
                sector_label: "SECTOR 61 // VIOLET SINGULARITY",
                slides: SINGULARITY_GATE_SLIDES,
            },
            CutsceneId::PrismRestored => CutsceneScript {
                id: self,
                sector_label: "SECTOR 100 // THE ZENITH CORE",
                slides: PRISM_RESTORED_SLIDES,
            },
        }
    }

    pub fn pre_level_cutscene(level: u32) -> Option<CutsceneId> {
        match level {
            1 => Some(CutsceneId::Prologue),
            11 => Some(CutsceneId::LaserAwakening),
            31 => Some(CutsceneId::PentominoStorm),
            61 => Some(CutsceneId::SingularityGate),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    use std::path::Path;

    #[test]
    fn all_cutscenes_have_valid_scripts_and_assets() {
        let mut keys = HashSet::new();
        for id in CutsceneId::ALL {
            assert!(keys.insert(id.key()), "Duplicate cutscene key {}", id.key());
            let script = id.script();
            assert!(!script.slides.is_empty(), "{:?} has no slides", id);
            for slide in script.slides {
                assert!(
                    slide.image_index < CUTSCENE_IMAGE_PATHS.len(),
                    "Invalid image_index {} in {:?}",
                    slide.image_index,
                    id
                );
                assert!(!slide.speaker.is_empty());
                assert!(!slide.heading.is_empty());
                assert!(!slide.body.is_empty());
                assert!(slide.zoom_end >= 1.0);
            }
        }
        for rel in CUTSCENE_IMAGE_PATHS {
            let full = Path::new("assets").join(rel);
            assert!(full.exists(), "Missing cutscene image asset: {:?}", full);
        }
    }

    #[test]
    fn legacy_save_without_seen_cutscenes_deserializes() {
        let legacy = r#"{
            "highest_unlocked": 5,
            "wisdom": 420,
            "chest_progress": 1,
            "stars_by_level": {"1": 3},
            "muted": false,
            "quality_tier": 0
        }"#;
        let parsed: crate::save::ProgressSave =
            serde_json::from_str(legacy).expect("legacy save should parse");
        assert_eq!(parsed.highest_unlocked, 5);
        assert!(parsed.seen_cutscenes.is_empty());
    }
}
