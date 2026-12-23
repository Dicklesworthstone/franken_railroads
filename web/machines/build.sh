#!/usr/bin/env bash
# Build the 3D stage's machinery: FrankenSim's gear, bearing and spring models for the browser.
# Writes machines/dist/machines.wasm and machines.js, which the stage imports.
#
#   TARGET_DIR=<dir>  cargo's target directory (default: under $BUILD_SSD, else $TMPDIR)
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
toolchain="$(sed -n 's/^channel *= *"\(.*\)"/\1/p' "$here/rust-toolchain.toml")"
target="${TARGET_DIR:-${BUILD_SSD:-${TMPDIR:-/tmp}}/frr-machines-target}"
# See .cargo/config.toml, which cargo doesn't read from a neutral directory.
export FRANKENSIM_DEPGRAPH_SALT="frankensim-workspace-dev-v1"
rustup target list --installed --toolchain "$toolchain" | grep -qx wasm32-unknown-unknown ||
  rustup target add wasm32-unknown-unknown --toolchain "$toolchain"
build=(cargo build --manifest-path "$here/Cargo.toml" --target-dir "$target" --release
  --target wasm32-unknown-unknown --lib)
if command -v rch >/dev/null 2>&1; then
  # As in ../engine/build.sh: the WASM target is here and not on the rch workers, and from a
  # neutral directory rch chooses its local lane.
  (cd "${TMPDIR:-/tmp}" && RUSTUP_TOOLCHAIN="$toolchain" rch exec -- "${build[@]}")
else
  RUSTUP_TOOLCHAIN="$toolchain" "${build[@]}"
fi
mkdir -p "$here/dist"
wasm-bindgen --target web --out-dir "$here/dist" --out-name machines \
  "$target/wasm32-unknown-unknown/release/rail_machines.wasm"
wasm-opt -O3 --enable-bulk-memory --enable-sign-ext --enable-nontrapping-float-to-int \
  --enable-mutable-globals --enable-reference-types --enable-multivalue \
  "$here/dist/machines_bg.wasm" -o "$here/dist/machines_bg.wasm"
printf 'machines_bg.wasm %d bytes, %d gzipped\n' "$(wc -c <"$here/dist/machines_bg.wasm")" \
  "$(gzip -9 -c "$here/dist/machines_bg.wasm" | wc -c)"
