#!/usr/bin/env bash
set -euo pipefail

echo "=== Building Neon Shape 3D (Bevy) for WebAssembly ==="
rustup target add wasm32-unknown-unknown

if ! command -v trunk >/dev/null 2>&1; then
  echo "Installing trunk..."
  cargo install --locked trunk
fi

trunk build --release
echo "Web build ready in ./dist/ — deploy ./dist/ to Netlify, Vercel, Cloudflare Pages, or itch.io!"
