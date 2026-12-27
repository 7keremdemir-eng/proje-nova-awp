#!/usr/bin/env bash
# Çekirdeği iki kez derler: çok iş parçacıklı (SharedArrayBuffer) ve tek iş parçacıklı (yedek). Sonra TypeScript.
# Gerekenler: rustup target add wasm32-unknown-unknown; rustup component add rust-src; npm i (typescript, @webgpu/types)
set -euo pipefail; cd "$(dirname "$0")"; H="${CARGO_TARGET_DIR:-target}"
ORTAK="-C target-feature=+simd128,+bulk-memory,+mutable-globals -C link-arg=-zstack-size=1048576"
RUSTFLAGS="$ORTAK" cargo build --release --lib --target wasm32-unknown-unknown --target-dir "$H/tek" &
# paylaşımlı bellek, atomik destekli std ister: std kaynaktan derlenir (kararlı derleyicide RUSTC_BOOTSTRAP ile)
RUSTC_BOOTSTRAP=1 RUSTFLAGS="-C target-feature=+atomics,+simd128,+bulk-memory,+mutable-globals -C link-arg=-zstack-size=1048576 -C link-arg=--shared-memory -C link-arg=--import-memory -C link-arg=--max-memory=67108864 -C link-arg=--export=__stack_pointer -C link-arg=--export=__wasm_init_tls -C link-arg=--export=__tls_size -C link-arg=--export=__tls_align" \
  cargo build --release --lib --target wasm32-unknown-unknown --target-dir "$H/cok" -Z build-std=std,panic_abort &
wait %1; wait %2
cp "$H/tek/wasm32-unknown-unknown/release/cekirdek.wasm" web/cekirdek.wasm; cp "$H/cok/wasm32-unknown-unknown/release/cekirdek.wasm" web/cekirdek-cok.wasm
npx tsc -p . ; ls -l web/*.wasm web/js/*.js | awk '{print $5, $9}'
