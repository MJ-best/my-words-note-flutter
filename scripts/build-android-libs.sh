#!/usr/bin/env bash
set -euo pipefail

# Cross-compiles lexora-ffi into Android JNI shared libraries (liblexora_ffi.so) with
# Google Play 16 KB page-size alignment (NDK r27+) and regenerates Kotlin UniFFI bindings.
#
# Usage:
#   ./scripts/build-android-libs.sh [--abis arm64-v8a,armeabi-v7a,x86_64] [--skip-bindgen]
#
# Prerequisites:
#   - Android NDK r27+ installed (auto-detected via ANDROID_NDK_HOME or ANDROID_HOME/ndk/*)
#   - rustup targets: aarch64-linux-android, armv7-linux-androideabi, x86_64-linux-android

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
ANDROID_DIR="$REPO_ROOT/android"
JNILIBS_DIR="$ANDROID_DIR/app/src/main/jniLibs"
KOTLIN_OUT="$ANDROID_DIR/app/src/main/java"
API_LEVEL=26

ABIS="arm64-v8a,armeabi-v7a,x86_64"
SKIP_BINDGEN=false

while [[ $# -gt 0 ]]; do
  case "$1" in
    --abis)
      ABIS="${2:-}"
      shift 2
      ;;
    --skip-bindgen)
      SKIP_BINDGEN=true
      shift
      ;;
    -h|--help)
      sed -n '3,12p' "$0"
      exit 0
      ;;
    *)
      echo "Unknown option: $1" >&2
      exit 1
      ;;
  esac
done

detect_ndk() {
  if [[ -n "${ANDROID_NDK_HOME:-}" && -d "$ANDROID_NDK_HOME" ]]; then
    echo "$ANDROID_NDK_HOME"
    return
  fi
  local sdk="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}"
  if [[ -z "$sdk" ]]; then
    for candidate in "$HOME/Library/Android/sdk" "$HOME/Android/Sdk" "/opt/android-sdk"; do
      if [[ -d "$candidate/ndk" ]]; then
        sdk="$candidate"
        break
      fi
    done
  fi
  if [[ -n "$sdk" && -d "$sdk/ndk" ]]; then
    local latest
    latest="$(ls -1 "$sdk/ndk" | sort -V | tail -n 1)"
    if [[ -n "$latest" && -d "$sdk/ndk/$latest" ]]; then
      echo "$sdk/ndk/$latest"
      return
    fi
  fi
  return 1
}

NDK_DIR="$(detect_ndk)" || {
  echo "Error: Android NDK not found. Install NDK r27+ via Android Studio SDK Manager or set ANDROID_NDK_HOME." >&2
  exit 1
}

case "$(uname -s)" in
  Darwin) HOST_TAG="darwin-x86_64" ;;
  Linux)  HOST_TAG="linux-x86_64" ;;
  *) echo "Unsupported host OS: $(uname -s)" >&2; exit 1 ;;
esac

TOOLCHAIN="$NDK_DIR/toolchains/llvm/prebuilt/$HOST_TAG/bin"
if [[ ! -d "$TOOLCHAIN" ]]; then
  echo "Error: NDK LLVM toolchain directory not found: $TOOLCHAIN" >&2
  exit 1
fi

echo "==> Using Android NDK: $NDK_DIR"
mkdir -p "$JNILIBS_DIR" "$KOTLIN_OUT"

build_abi() {
  local abi="$1"
  local rust_target=""
  local clang_prefix=""
  local target_upper=""
  local target_under=""

  case "$abi" in
    arm64-v8a)
      rust_target="aarch64-linux-android"
      clang_prefix="aarch64-linux-android${API_LEVEL}"
      target_upper="AARCH64_LINUX_ANDROID"
      target_under="aarch64_linux_android"
      ;;
    armeabi-v7a)
      rust_target="armv7-linux-androideabi"
      clang_prefix="armv7a-linux-androideabi${API_LEVEL}"
      target_upper="ARMV7_LINUX_ANDROIDEABI"
      target_under="armv7_linux_androideabi"
      ;;
    x86_64)
      rust_target="x86_64-linux-android"
      clang_prefix="x86_64-linux-android${API_LEVEL}"
      target_upper="X86_64_LINUX_ANDROID"
      target_under="x86_64_linux_android"
      ;;
    *)
      echo "Unsupported ABI: $abi" >&2
      exit 1
      ;;
  esac

  echo "==> Building lexora-ffi ($abi -> $rust_target, 16 KB page alignment)..."
  rustup target add "$rust_target" >/dev/null 2>&1 || true

  local cc="$TOOLCHAIN/${clang_prefix}-clang"
  local ar="$TOOLCHAIN/llvm-ar"
  local ranlib="$TOOLCHAIN/llvm-ranlib"

  env \
    "CC_${target_under}=$cc" \
    "AR_${target_under}=$ar" \
    "RANLIB_${target_under}=$ranlib" \
    "CARGO_TARGET_${target_upper}_LINKER=$cc" \
    "CARGO_TARGET_${target_upper}_RUSTFLAGS=-C link-arg=-Wl,-z,max-page-size=16384" \
    cargo build --manifest-path "$REPO_ROOT/Cargo.toml" -p lexora-ffi --lib --release --target "$rust_target"

  mkdir -p "$JNILIBS_DIR/$abi"
  cp "$REPO_ROOT/target/$rust_target/release/liblexora_ffi.so" "$JNILIBS_DIR/$abi/liblexora_ffi.so"
  "$TOOLCHAIN/llvm-strip" --strip-unneeded "$JNILIBS_DIR/$abi/liblexora_ffi.so" || true
  ls -lh "$JNILIBS_DIR/$abi/liblexora_ffi.so"
}

FIRST_UNSTRIPPED_SO=""

IFS=',' read -r -a ABI_ARRAY <<< "$ABIS"
for abi in "${ABI_ARRAY[@]}"; do
  abi="$(echo "$abi" | tr -d '[:space:]')"
  if [[ -n "$abi" ]]; then
    build_abi "$abi"
    if [[ -z "$FIRST_UNSTRIPPED_SO" ]]; then
      case "$abi" in
        arm64-v8a)   FIRST_UNSTRIPPED_SO="$REPO_ROOT/target/aarch64-linux-android/release/liblexora_ffi.so" ;;
        armeabi-v7a) FIRST_UNSTRIPPED_SO="$REPO_ROOT/target/armv7-linux-androideabi/release/liblexora_ffi.so" ;;
        x86_64)      FIRST_UNSTRIPPED_SO="$REPO_ROOT/target/x86_64-linux-android/release/liblexora_ffi.so" ;;
      esac
    fi
  fi
done

if [[ "$SKIP_BINDGEN" == "false" && -n "$FIRST_UNSTRIPPED_SO" ]]; then
  echo "==> Generating Kotlin UniFFI bindings from unstripped $FIRST_UNSTRIPPED_SO..."
  cargo run --manifest-path "$REPO_ROOT/Cargo.toml" -p lexora-ffi --features bindgen-cli --bin uniffi-bindgen -- generate \
    --library "$FIRST_UNSTRIPPED_SO" \
    --language kotlin \
    --no-format \
    --out-dir "$KOTLIN_OUT"
fi

echo "==> Android native libraries & Kotlin UniFFI bindings ready!"
