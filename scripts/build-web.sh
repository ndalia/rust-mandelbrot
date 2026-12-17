#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
output=${1:-build-web}
mkdir -p "$output"
cp web/*.html web/*.js web/*.css "$output/"
rustc --edition=2021 --target wasm32-unknown-unknown --crate-type cdylib \
  -C opt-level=3 -C panic=abort -A dead_code web/wasm.rs -o "$output/demo.wasm"
