# Android Performance Guidelines (Bevy Engine Edition)

Practical optimization and packaging rules learned and verified while bringing **Neon Shape: Block Puzzle 3D** (Bevy 0.15 + Rust + WGSL) to smooth native Vulkan execution on mid-range Android hardware (tested on Qualcomm Snapdragon 678 / Adreno 612 at `1080×2400`).

---

## 1. Android Build & Native Runtime Setup (`Cargo.toml` + `cargo-apk`)

- **Match Activity & C++ Runtime Features:**
  - When packaging with `cargo-apk`, use `android-native-activity` (matches `android.app.NativeActivity` without requiring Gradle/DEX compilation for `GameActivity`).
  - Always include `"android_shared_stdcxx"` in `[target.'cfg(target_os = "android")'.dependencies]`:
    ```toml
    [target.'cfg(target_os = "android")'.dependencies]
    bevy = { version = "0.15", default-features = false, features = ["android-native-activity", "android_shared_stdcxx"] }
    ```
    Without `android_shared_stdcxx`, `oboe-sys` (`bevy_audio`) fails at app startup with `UnsatisfiedLinkError: dlopen failed: cannot locate symbol "__cxa_pure_virtual"`. With it enabled, `cargo-apk` automatically bundles `lib/arm64-v8a/libc++_shared.so`.
- **Release Profile:**
  - Compile release APKs with `opt-level = 3`, `lto = "thin"`, `codegen-units = 1`, `strip = true`, and verify with `apksigner verify` and `aapt dump badging`.
- **Clean Conditional Compilation:**
  - Gate web/desktop-only constants (such as `SAVE_KEY` in `src/save.rs`) with `#[cfg(not(target_os = "android"))]` so Android builds compile with zero warnings.

---

## 2. Decouple 3D Render Resolution from Crisp Native UI

High-DPI phones (`1080×2400` / 440 DPI = 2.59M pixels) severely bottleneck tile-based mobile GPUs when shading full-screen 3D shaders at native resolution.

- **Offscreen Scaled 3D Target + Native 2D UI Compositor (`src/camera.rs`):**
  - On Android, render `Camera3d` (`order: -1`) into a scaled `RenderTarget::Image` (`TextureFormat::bevy_default()`, `ImageSampler::linear()`).
  - Spawn a lightweight `Camera2d` (`order: 1`, `Msaa::Off`, `ClearColorConfig::None`, `IsDefaultUiCamera`) and display the 3D `Image` in a fullscreen `ImageNode` at `GlobalZIndex(-100)`.
  - Result: **3D fragment cost drops by 3×–7×** while fonts, borders, and glass UI stay razor-sharp at native `1080×2400`.
- **Android Resolution Scales (`QualityTier::render_scale` in `src/state.rs`):**
  - `High`: `0.62×`
  - `Balanced` *(default on Android)*: `0.48×`
  - `Battery`: `0.36×`
  - Desktop/Web: `1.0×` (renders directly to `Window`, zero extra pass).
- **Scale Pointer Coordinates for Raycasting (`src/gameplay.rs`):**
  - Always map window logical pointer/touch coordinates into the 3D camera's viewport size before calling `camera.viewport_to_world`:
    ```rust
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
    ```

---

## 3. Eliminate Tile-Based Mobile GPU Stalls (Adreno / Mali)

Mobile GPUs (Adreno 6xx, Mali-Gxx) use small on-chip tile memory (GMEM). Expensive multi-target passes cause GMEM spills and frame times above 80–130 ms:

- **Default Android to Mobile-Friendly Settings (`src/save.rs`):**
  - Default `ProgressSave::default().quality_tier` to `1` (`QualityTier::Balanced`) on Android (`#[cfg(target_os = "android")]`), instead of `0` (`High`).
- **Turn Off MSAA on Android (`Msaa::Off`):**
  - `Msaa::Sample4` / `Sample2` with HDR `Rgba16Float` multiplies GMEM footprint and stalls tile resolves. Keep MSAA on Desktop/Web tiers only.
- **Use SDR (`hdr: false`, `Tonemapping::None`) and Remove `Bloom` on Mobile:**
  - Setting `bloom.intensity` low does **not** disable the Bloom render-graph passes. Actually `remove::<Bloom>()` from the camera entity (`sync_quality_settings` in `src/camera.rs`) so the 6+ mip-chain downsample/upsample passes are skipped completely.
  - Design custom WGSL shaders with built-in edge glow, fresnel rims, and additive halos so visuals stay vibrant even in SDR without post-process Bloom.
- **Disable Unused Directional Shadow Maps on Android (`src/board.rs`):**
  - Custom WGSL materials that compute lighting manually do not sample Bevy's shadow maps, yet `shadows_enabled: true` still forces a full multi-cascade shadow render pass every frame.
  - Set `shadows_enabled: false` on Android; on Desktop/Web, cap `DirectionalLightShadowMap { size: 1024 }` and `CascadeShadowConfigBuilder { num_cascades: 1, .. }`.

---

## 4. Optimize Custom WGSL Fragment Shaders

Full-screen background shaders (`cosmic_sky.wgsl`, `cosmic_floor.wgsl`) and transparent overlays (`crystal_shell.wgsl`, `laser_wall.wgsl`) run per pixel:

- **Reduce Noise Octaves & Avoid `sin()` Hashes:**
  - Replace `fract(sin(dot(...)) * 43758.5)` with arithmetic dot-fract hashes (`fract((p.x + p.y) * p.x)`).
  - Use a single 3D noise octave + cheap trig swirl in `cosmic_sky.wgsl` instead of multi-octave 3D FBM (`16 × hash3` -> `8 × hash3`).
  - Use 2-octave `fbm2` instead of 4-octave `fbm` in `laser_wall.wgsl`.
- **Avoid Expensive Trig Projections Per Pixel:**
  - Replace per-pixel `atan2` + `asin` spherical star projections with `d.xz / (abs(d.y) + 0.42)`.
- **Avoid High-Exponent `pow()` & Duplicate Caustics:**
  - Replace `pow(ndoth, 110.0)` and `pow(ndoth, 54.0)` with repeated squaring (`s2`, `s4`, `s16`, `s64`).
  - Evaluate `caustic_pattern` once and apply cheap RGB phase tinting instead of calling it 3 times per fragment.
- **Trim Background Mesh Subdivision:**
  - Use `Sphere::new(72.0).mesh().uv(16, 12)` instead of `uv(32, 24)` for sky domes.

---

## 5. Batch Materials, Meshes, Physics & UI Updates

- **Cache Repeated Materials & Meshes (`src/board.rs`, `src/gameplay.rs`, `src/vfx.rs`):**
  - Share a single `Handle<LaserWallMaterial>` across all laser walls in a level instead of allocating one material per wall.
  - Pre-create and cache shared `Cuboid` piece meshes (per `cell_size`), rim material, and palette core materials in `SceneHandles`.
  - Cache `shard_mats` and `spark_mats` by `color_hex` in `VfxSharedAssets` instead of calling `materials.add(...)` on every spark/shatter burst.
- **Scale `FixedUpdate` Frequency for Mobile (`src/vfx.rs`):**
  - Run `Time::<Fixed>` at `60.0` Hz on Android (`120.0` Hz on Desktop/Web) so transient frame drops do not trigger multiple physics sub-steps per frame.
- **Never Mutate Unchanged `Text` Components (`src/ui.rs`):**
  - Writing `text.0 = ...` unconditionally every frame marks `Changed<Text>`, forcing `cosmic-text` glyph shaping and `taffy` UI layout recalculation every frame.
  - Compare `if t.0 != next { t.0 = next; }` before mutating, and throttle live FPS readout updates (e.g. `0.25s`).
- **Lightweight UI Assets (`src/ui_glass.rs`, `src/ui.rs`):**
  - Prefer procedural frosted-glass `Node` styles (`BackgroundColor`, `1px` `BorderColor`, `BorderRadius`) over loading multiple large `.webp` UI frame textures into mobile VRAM.

---

## 6. Safe Level Generation & On-Device Profiling

- **Never Panic on Odd Grid Tilings (`src/levels.rs`):**
  - If a puzzle grid can have odd dimensions (e.g. `5×5 = 25`, `7×7 = 49`), an even-sized fallback like `"DOMINO"` (2 cells) alone can never tile the grid. Always include 3-cell pieces (`"L3"`, `"I3"`) in odd-grid pools and provide a deterministic constructive fallback instead of `.expect(...)`, verified by a unit test covering all levels (`1..=100`).
- **Android Device Verification Commands:**
  - Check native Vulkan/GLES driver & crashes: `adb logcat -b crash -d` and `adb logcat -d --pid=$(adb shell pidof <pkg>)`
  - Measure actual SurfaceFlinger frame intervals: `adb shell dumpsys SurfaceFlinger --latency "<activity>#0"`
  - Check CPU thread load: `adb shell top -b -n 1 -p <pid> -H`
