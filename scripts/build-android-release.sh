#!/usr/bin/env bash
set -euo pipefail

# Builds a Google Play Store App Bundle (.aab) and optional APK for LEXORA Android.
# Usage:
#   ./scripts/build-android-release.sh [--skip-rust] [--apk] [--version-code N] [--version-name X.Y.Z]

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
ANDROID_DIR="$REPO_ROOT/android"

SKIP_RUST=false
BUILD_APK=false
EXTRA_PROPS=()

while [[ $# -gt 0 ]]; do
  case "$1" in
    --skip-rust) SKIP_RUST=true; shift ;;
    --apk) BUILD_APK=true; shift ;;
    --version-code) EXTRA_PROPS+=("-PLEXORA_VERSION_CODE=${2:-1}"); shift 2 ;;
    --version-name) EXTRA_PROPS+=("-PLEXORA_VERSION_NAME=${2:-1.0.0}"); shift 2 ;;
    -h|--help)
      sed -n '3,6p' "$0"
      exit 0
      ;;
    *) echo "Unknown option: $1" >&2; exit 1 ;;
  esac
done

if [[ "$SKIP_RUST" == "false" || ! -f "$ANDROID_DIR/app/src/main/jniLibs/arm64-v8a/liblexora_ffi.so" ]]; then
  "$REPO_ROOT/scripts/build-android-libs.sh"
fi

if [[ -f "$ANDROID_DIR/keystore.properties" ]]; then
  echo "==> Using release signing config from android/keystore.properties"
else
  echo "Warning: android/keystore.properties not found — building UNSIGNED release bundle."
  echo "Run ./scripts/setup-android-local.sh to create a Google Play upload keystore."
fi

GRADLE_CMD="gradle"
if [[ -x "$ANDROID_DIR/gradlew" ]]; then
  GRADLE_CMD="$ANDROID_DIR/gradlew"
fi

TASKS=("bundleRelease")
if [[ "$BUILD_APK" == "true" ]]; then
  TASKS+=("assembleRelease")
fi

(cd "$ANDROID_DIR" && "$GRADLE_CMD" "${TASKS[@]}" ${EXTRA_PROPS[@]+"${EXTRA_PROPS[@]}"})

AAB_PATH="$ANDROID_DIR/app/build/outputs/bundle/release/app-release.aab"
echo ""
echo "============================================================"
echo "Google Play App Bundle ready:"
echo "  $AAB_PATH"
ls -lh "$AAB_PATH"
echo "Metadata & graphics: docs/play-store/"
echo "============================================================"
