#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
JNI_DIR="$ROOT_DIR/app/src/main/jniLibs"

mkdir -p "$JNI_DIR/arm64-v8a"
(
    cd "$ROOT_DIR/rust_core"
    cargo check --all-targets
    cargo ndk -t arm64-v8a -o "$JNI_DIR" build --release
)
./gradlew :app:installDebug
