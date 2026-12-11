use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[cfg(not(target_os = "android"))]
const SAVE_KEY: &str = "neon_shape_3d_bevy_save_v1";

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ProgressSave {
    pub highest_unlocked: u32,
    pub wisdom: u32,
    pub chest_progress: u32,
    pub stars_by_level: HashMap<u32, u32>,
    pub muted: bool,
    pub quality_tier: u8,
    #[serde(default)]
    pub seen_cutscenes: Vec<String>,
}

impl Default for ProgressSave {
    fn default() -> Self {
        Self {
            highest_unlocked: 1,
            wisdom: 120,
            chest_progress: 2,
            stars_by_level: HashMap::new(),
            muted: false,
            quality_tier: if cfg!(target_os = "android") { 1 } else { 0 },
            seen_cutscenes: Vec::new(),
        }
    }
}

impl ProgressSave {
    pub fn has_seen_cutscene(&self, key: &str) -> bool {
        self.seen_cutscenes.iter().any(|s| s == key)
    }

    pub fn mark_cutscene_seen(&mut self, key: &str) -> bool {
        if self.has_seen_cutscene(key) {
            return false;
        }
        self.seen_cutscenes.push(key.to_string());
        true
    }
}

#[cfg(target_arch = "wasm32")]
pub fn load_progress() -> ProgressSave {
    let result = web_sys::window()
        .and_then(|w| w.local_storage().ok().flatten())
        .and_then(|s| s.get_item(SAVE_KEY).ok().flatten())
        .and_then(|raw| serde_json::from_str::<ProgressSave>(&raw).ok());
    result.unwrap_or_default()
}

#[cfg(target_arch = "wasm32")]
pub fn save_progress(save: &ProgressSave) {
    if let Ok(json) = serde_json::to_string(save) {
        if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
            let _ = storage.set_item(SAVE_KEY, &json);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn native_save_path() -> std::path::PathBuf {
    #[cfg(target_os = "android")]
    {
        std::path::PathBuf::from("/data/data/com.neonshape.blockpuzzle3d/files/neon_shape_save.json")
    }
    #[cfg(not(target_os = "android"))]
    {
        std::path::PathBuf::from(format!("{}.json", SAVE_KEY))
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn load_progress() -> ProgressSave {
    let path = native_save_path();
    std::fs::read_to_string(path)
        .ok()
        .and_then(|raw| serde_json::from_str::<ProgressSave>(&raw).ok())
        .unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn save_progress(save: &ProgressSave) {
    let path = native_save_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(save) {
        let _ = std::fs::write(path, json);
    }
}

pub fn trigger_haptics(duration_ms: u32) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(win) = web_sys::window() {
            let _ = win.navigator().vibrate_with_duration(duration_ms);
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = duration_ms;
    }
}
