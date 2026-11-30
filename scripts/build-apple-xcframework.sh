#!/usr/bin/env bash
set -euo pipefail

# Builds a unified multiplatform LexoraCore.xcframework supporting:
#   - iOS Device (aarch64-apple-ios)
#   - iOS Simulator (aarch64-apple-ios-sim + x86_64-apple-ios universal)
#   - macOS Universal (aarch64-apple-darwin + x86_64-apple-darwin)
# and regenerates UniFFI Swift bindings + Xcode project (if XcodeGen is installed).
#
# Prerequisites on macOS:
#   rustup target add aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios \
#                     aarch64-apple-darwin x86_64-apple-darwin
#   brew install xcodegen

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APPLE_DIR="$REPO_ROOT/apple"
OUT_DIR="$APPLE_DIR/build"
GENERATED_DIR="$APPLE_DIR/LexoraApp/Generated"
HEADERS_DIR="$OUT_DIR/headers"

mkdir -p "$OUT_DIR/ios-sim" "$OUT_DIR/macos" "$GENERATED_DIR" "$HEADERS_DIR"

echo "==> Building lexora-ffi for iOS Device (aarch64-apple-ios)..."
cargo build -p lexora-ffi --lib --release --target aarch64-apple-ios

echo "==> Building lexora-ffi for iOS Simulator (arm64 + x86_64)..."
cargo build -p lexora-ffi --lib --release --target aarch64-apple-ios-sim
cargo build -p lexora-ffi --lib --release --target x86_64-apple-ios
lipo -create \
  "$REPO_ROOT/target/aarch64-apple-ios-sim/release/liblexora_ffi.a" \
  "$REPO_ROOT/target/x86_64-apple-ios/release/liblexora_ffi.a" \
  -output "$OUT_DIR/ios-sim/liblexora_ffi.a"

echo "==> Building lexora-ffi for macOS Universal (arm64 + x86_64)..."
cargo build -p lexora-ffi --lib --release --target aarch64-apple-darwin
cargo build -p lexora-ffi --lib --release --target x86_64-apple-darwin
lipo -create \
  "$REPO_ROOT/target/aarch64-apple-darwin/release/liblexora_ffi.a" \
  "$REPO_ROOT/target/x86_64-apple-darwin/release/liblexora_ffi.a" \
  -output "$OUT_DIR/macos/liblexora_ffi.a"

echo "==> Generating Swift UniFFI bindings..."
cargo run -p lexora-ffi --features bindgen-cli --bin uniffi-bindgen -- generate \
  --library "$REPO_ROOT/target/aarch64-apple-darwin/release/liblexora_ffi.a" \
  --language swift \
  --out-dir "$GENERATED_DIR"

rm -rf "$HEADERS_DIR"
mkdir -p "$HEADERS_DIR"
cp "$GENERATED_DIR/lexora_ffiFFI.h" "$HEADERS_DIR/"
cp "$GENERATED_DIR/lexora_ffiFFI.modulemap" "$HEADERS_DIR/module.modulemap"

echo "==> Packaging multiplatform apple/LexoraCore.xcframework..."
rm -rf "$APPLE_DIR/LexoraCore.xcframework"
xcodebuild -create-xcframework \
  -library "$REPO_ROOT/target/aarch64-apple-ios/release/liblexora_ffi.a" \
  -headers "$HEADERS_DIR" \
  -library "$OUT_DIR/ios-sim/liblexora_ffi.a" \
  -headers "$HEADERS_DIR" \
  -library "$OUT_DIR/macos/liblexora_ffi.a" \
  -headers "$HEADERS_DIR" \
  -output "$APPLE_DIR/LexoraCore.xcframework"

if command -v xcodegen >/dev/null 2>&1; then
  echo "==> Generating apple/Lexora.xcodeproj via XcodeGen..."
  (cd "$APPLE_DIR" && xcodegen generate)
  echo "Done! Open apple/Lexora.xcodeproj in Xcode to run or archive Lexora-iOS and Lexora-macOS."
else
  echo "XCFramework ready at apple/LexoraCore.xcframework."
  echo "Install XcodeGen ('brew install xcodegen') and run 'cd apple && xcodegen generate' to generate Lexora.xcodeproj."
fi
