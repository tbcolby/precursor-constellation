#!/bin/sh
# Build the browser artifact without embedding checkout or registry locations.
set -eu
cd "$(dirname "$0")/.."
src=$(pwd -P)
registry=$(cd "${CARGO_HOME:-$HOME/.cargo}" && pwd -P)
sep=$(printf '\037')
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$src=app$sep--remap-path-prefix=$registry=cargo"
cargo build --manifest-path web/Cargo.toml --release --target wasm32-unknown-unknown --locked
file="${CARGO_TARGET_DIR:-web/target}/wasm32-unknown-unknown/release/constellation_web.wasm"
if LC_ALL=C grep -aFq -e "$HOME/" -e "$registry/" -e "$src/" "$file"; then
    echo "Local build paths detected. Withholding module." >&2
    exit 1
fi
printf '%s\n' "$file"
