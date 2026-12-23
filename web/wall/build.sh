#!/bin/sh
set -eu
cd "$(dirname "$0")/../.."
mkdir -p target
rustc --edition=2024 --target wasm32-unknown-unknown --crate-type cdylib \
  -C opt-level=3 -C strip=symbols -C panic=abort -D warnings \
  web/wall/bindings.rs -o target/osiris-wall.wasm
