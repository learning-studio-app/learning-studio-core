#!/usr/bin/env bash
# Builds the Node package into pkg/node/. Needs clang, llvm-ar and wasm-bindgen.
set -euo pipefail
cd "$(dirname "$0")/.."

version=0.2.132
bindgen=${WASM_BINDGEN:-wasm-bindgen}
if [ "$("$bindgen" --version 2>/dev/null)" != "wasm-bindgen $version" ]; then
  echo "need wasm-bindgen $version: cargo install --locked wasm-bindgen-cli --version $version" >&2
  exit 1
fi

# SQLite is C, and GNU ar can't index WebAssembly objects.
if [ -z "${AR_wasm32_unknown_unknown:-}" ] && ! command -v llvm-ar >/dev/null; then
  AR_wasm32_unknown_unknown=$(compgen -c llvm-ar- | sort -V | tail -n 1)
  export AR_wasm32_unknown_unknown
fi

CARGO_PROFILE_RELEASE_OPT_LEVEL=s \
CARGO_PROFILE_RELEASE_LTO=true \
CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1 \
CARGO_PROFILE_RELEASE_STRIP=debuginfo \
  cargo build --locked --release --target wasm32-unknown-unknown -p learning-studio-wasm

out=pkg/node
rm -rf "$out"
"$bindgen" --target web --no-typescript --remove-name-section --remove-producers-section --out-dir "$out" --out-name core \
  "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/learning_studio_wasm.wasm"
cp crates/wasm/js/index.mjs crates/wasm/js/index.d.ts "$out/"
cp gen/ts/learning_studio/v1/knowledge_pb.d.ts "$out/"
cat >"$out/package.json" <<'JSON'
{
  "name": "learning-studio-core",
  "private": true,
  "type": "module",
  "license": "GPL-3.0-only",
  "exports": { ".": { "types": "./index.d.ts", "default": "./index.mjs" } }
}
JSON
