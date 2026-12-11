# Neon Shape: Block Puzzle 3D — Bevy Engine Edition (Web + Android)

<p align="center">
  <img src="screenshots/app_icon.png" alt="Neon Shape 3D Icon" width="140" />
</p>

Complete Rust / **Bevy 0.15** port and mobile-optimized upgrade of **Neon Shape: Block Puzzle 3D**, built from a single codebase for **Android (ARM64 APK via `cargo-apk`)**, **Web (WebAssembly / WebGL2)**, and **Desktop**.

## Screenshots

### Minimalist Frosted-Glass UI & 3D Crystal Showcase (Android)
![Neon Shape 3D — Minimalist Glass UI on Android](screenshots/title_glass_ui.png)

## Key Features & Upgrades
- **Zero-GC Native ECS & Batched Meshes**: Eliminates JavaScript garbage-collection spikes with compiled Rust/ARM64/WASM ECS systems, shared piece meshes/materials, and cached VFX materials.
- **Minimalist Frosted-Glass UI**: Procedural translucent glass HUD, floating capsule action dock (`SMASH`, `UNDO`, `HINT`), level selector grid, and victory overlay designed for both portrait and landscape screens ([`src/ui_glass.rs`](src/ui_glass.rs), [`src/ui.rs`](src/ui.rs)).
- **360° Drag-Out-of-Bounds Camera Rotation**: Drag anywhere outside the board bounds (touch or left mouse) to orbit smoothly around the 3D puzzle board while keeping board-interior drags dedicated to tracing polyomino shapes.
- **7 Custom WGSL Shaders**: Ported `crystal_shell`, `laser_wall`, `holo_board`, `plasma_ribbon`, `cosmic_floor`, `cosmic_sky`, and `holo_ghost` with chromatic caustics, volumetric plasma arcs, cursor ripples, and shockwaves, optimized for mobile tile GPUs.
- **Low-Resolution 3D + Crisp Native UI on Android**: Decouples the 3D render target (`0.48×` default `GFX: BALANCED`, `0.36×` `GFX: BATTERY`, `0.62×` `GFX: HIGH`) from a native-resolution `Camera2d` UI compositor, paired with SDR rendering and no MSAA/shadow stalls on mid-range GPUs (see [`androidPerformance_guidelines.md`](androidPerformance_guidelines.md)).
- **100 Validated Brain Levels**: Deterministic level generator covering `4×4` through `7×7` grids with 3-cell, 4-cell, and 5-cell polyominoes and Golden Laser Walls.
- **Cross-Platform Persistent Saves**: Saves unlocked levels, stars, Wisdom, mute state, and quality tier to `localStorage` on Web and JSON app storage on Android/Desktop.
- **Original 3D & Audio Assets**: Includes Blender `.glb` models (`crystal_block`, `laser_emitter`, `board_corner_pylon`, `victory_star`), `.mp3` SFX, and Android adaptive + legacy mipmap launcher icons.

## Quick Start

### 1. Android (ARM64 APK)
Requires Android SDK (API 26–35) + NDK (`ANDROID_HOME` and `ANDROID_NDK_ROOT` set).
```powershell
rustup target add aarch64-linux-android
cargo install --locked cargo-apk

# Point release signing to a keystore (e.g. Android debug keystore for local testing)
$env:CARGO_APK_RELEASE_KEYSTORE = "$env:USERPROFILE\.android\debug.keystore"
$env:CARGO_APK_RELEASE_KEYSTORE_PASSWORD = "android"

# Build signed ARM64 APK under target/release/apk/neon_shape_bevy.apk
cargo apk build --release --lib
```
Or on bash/Linux/macOS:
```bash
./scripts/build-android.sh
```

### 2. Web (WebAssembly)
```bash
rustup target add wasm32-unknown-unknown
cargo install --locked trunk

# Local dev server (http://127.0.0.1:8080)
trunk serve

# Production bundle in ./dist/
./scripts/build-web.sh
```

### 3. Desktop (Windows / macOS / Linux)
```bash
cargo run --release
```

## Controls
- **Touch / Left-Drag Inside Board**: Trace polyomino shapes on the holographic grid (drag back over the previous cell to backtrack; Golden Laser Walls block crossing).
- **Touch / Left-Drag Outside Board Bounds (or Right-Drag / Arrow Keys)**: Orbit the 3D camera freely around the board.
- **Shortcuts**: `S` / `1` Smash, `Z` / `U` / `2` Undo, `H` / `3` Hint, `R` Reset, `A` AI Auto-Play, `L` 100 Levels, `M` Mute, `Q` Cycle Quality Tier, `F` Toggle FPS HUD.

## Android Performance Guide
See [`androidPerformance_guidelines.md`](androidPerformance_guidelines.md) for the Bevy Android optimization patterns used in this project.
