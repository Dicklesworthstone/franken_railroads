#!/usr/bin/env bash
# Build the site's engine: the `cargo xtask` railroad commands as one WASI program.
# Writes engine/dist/frr.wasm, which src/build.ts picks up and fingerprints.
#
#   TARGET_DIR=<dir>  cargo's target directory (default: under $BUILD_SSD, else $TMPDIR)
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
toolchain="$(sed -n 's/^channel *= *"\(.*\)"/\1/p' "$here/../../rust-toolchain.toml")"
target="${TARGET_DIR:-${BUILD_SSD:-${TMPDIR:-/tmp}}/frr-web-target}"
rustup target list --installed --toolchain "$toolchain" | grep -qx wasm32-wasip1 ||
  rustup target add wasm32-wasip1 --toolchain "$toolchain"
build=(cargo build --manifest-path "$here/Cargo.toml" --target-dir "$target" --release
  --target wasm32-wasip1 --bin frr-web)
if command -v rch >/dev/null 2>&1; then
  # The WASM target is installed here, not on the rch workers. From a neutral
  # directory rch chooses its local lane.
  (cd "${TMPDIR:-/tmp}" && RUSTUP_TOOLCHAIN="$toolchain" rch exec -- "${build[@]}")
else
  RUSTUP_TOOLCHAIN="$toolchain" "${build[@]}"
fi
mkdir -p "$here/dist"
wasm-opt -O3 --enable-bulk-memory --enable-sign-ext --enable-nontrapping-float-to-int \
  --enable-mutable-globals "$target/wasm32-wasip1/release/frr-web.wasm" -o "$here/dist/frr.wasm"
printf 'frr.wasm %d bytes, %d gzipped\n' "$(wc -c <"$here/dist/frr.wasm")" "$(gzip -9 -c "$here/dist/frr.wasm" | wc -c)"
