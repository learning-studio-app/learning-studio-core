#!/bin/sh
# Regenerates gen/ from proto/. Needs cargo, node and dart.
set -eu
cd "$(dirname "$0")/.."
[ -d node_modules ] || npm ci
(cd gen/dart && dart pub get >/dev/null)
npx buf lint
npx buf generate
cargo run --quiet --locked -p gen
cargo fmt -p learning-studio-proto
dart format gen/dart/lib >/dev/null
