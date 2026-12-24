#!/usr/bin/env bash
# Builds the engine as WebAssembly into apps/engine-web/pkg, where the page's worker reads it.
# CARGO names another command to run cargo with.
set -euo pipefail
cd "$(dirname "$0")/../.."
cargo=${CARGO:-cargo}
target=wasm32-unknown-unknown
$cargo build --locked --manifest-path Cargo.toml -p fusionspace-app-engine-web --lib --profile web --target $target
folder=${CARGO_TARGET_DIR:-target}
$cargo run --locked --manifest-path Cargo.toml -p fusionspace-app-bindgen -- "$folder/$target/web/app_engine_web.wasm" engine-web/pkg
