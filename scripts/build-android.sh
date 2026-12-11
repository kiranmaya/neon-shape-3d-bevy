#!/usr/bin/env bash
set -euo pipefail

echo "=== Building Neon Shape 3D (Bevy) for Android (ARM64) ==="
rustup target add aarch64-linux-android

if ! command -v cargo-apk >/dev/null 2>&1; then
  echo "Installing cargo-apk..."
  cargo install --locked cargo-apk
fi

if [ -z "${ANDROID_SDK_ROOT:-}" ] && [ -z "${ANDROID_HOME:-}" ]; then
  echo "ERROR: Set ANDROID_SDK_ROOT (or ANDROID_HOME) and ANDROID_NDK_ROOT before building."
  exit 1
fi

cargo apk build --release --lib
echo "APK built under target/release/apk/"
