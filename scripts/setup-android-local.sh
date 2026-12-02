#!/usr/bin/env bash
set -euo pipefail

# One-shot local setup for LEXORA Android (Google Play Store .aab).
# Usage:
#   ./scripts/setup-android-local.sh [--reconfigure] [--skip-build]

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
ANDROID_DIR="$REPO_ROOT/android"
KEYSTORE_PROPS="$ANDROID_DIR/keystore.properties"
KEYSTORE_FILE="$ANDROID_DIR/lexora-upload.jks"

RECONFIGURE=false
SKIP_BUILD=false

for arg in "$@"; do
  case "$arg" in
    --reconfigure) RECONFIGURE=true ;;
    --skip-build) SKIP_BUILD=true ;;
    -h|--help)
      sed -n '3,6p' "$0"
      exit 0
      ;;
    *) echo "Unknown option: $arg" >&2; exit 1 ;;
  esac
done

echo "==> [1/4] Checking Java, Rust, and Android SDK/NDK..."
if ! command -v java >/dev/null 2>&1; then
  echo "Error: JDK 17+ is required (install via Android Studio or Homebrew: brew install openjdk@17)." >&2
  exit 1
fi
java -version 2>&1 | head -n 1

if ! command -v rustup >/dev/null 2>&1; then
  echo "Error: rustup is not installed." >&2
  exit 1
fi

echo "==> [2/4] Ensuring Android Rust targets are installed..."
rustup target add \
  aarch64-linux-android \
  armv7-linux-androideabi \
  x86_64-linux-android

echo "==> [3/4] Configuring android/keystore.properties & Upload Keystore (gitignored)..."
if [[ -f "$KEYSTORE_PROPS" && "$RECONFIGURE" == "false" ]]; then
  echo "Found existing $KEYSTORE_PROPS (pass --reconfigure to overwrite)."
else
  APP_ID="${LEXORA_APPLICATION_ID:-}"
  if [[ -z "$APP_ID" ]]; then
    echo ""
    echo "Google Play 고유 Application ID 입력 (Apple Bundle ID와 동일하게 맞추면 관리가 편합니다, 예: com.mjbest.lexora)"
    read -r -p "applicationId: " APP_ID
  fi
  APP_ID="$(echo "$APP_ID" | tr -d '[:space:]')"
  if [[ -z "$APP_ID" || "$APP_ID" != *.* ]]; then
    echo "Error: Valid reverse-DNS applicationId (e.g. com.mjbest.lexora) is required." >&2
    exit 1
  fi

  STORE_PASS="${LEXORA_STORE_PASSWORD:-}"
  if [[ -z "$STORE_PASS" ]]; then
    read -r -s -p "Upload Keystore password (6자 이상): " STORE_PASS
    echo ""
  fi
  if [[ ${#STORE_PASS} -lt 6 ]]; then
    echo "Error: Keystore password must be at least 6 characters." >&2
    exit 1
  fi

  if [[ ! -f "$KEYSTORE_FILE" ]]; then
    echo "==> Generating Google Play Upload Keystore at android/lexora-upload.jks..."
    keytool -genkeypair -v \
      -keystore "$KEYSTORE_FILE" \
      -storetype PKCS12 \
      -keyalg RSA \
      -keysize 2048 \
      -validity 10000 \
      -alias lexora-upload \
      -storepass "$STORE_PASS" \
      -keypass "$STORE_PASS" \
      -dname "CN=LEXORA, OU=Mobile, O=LEXORA, L=Seoul, C=KR"
    echo "IMPORTANT: Back up android/lexora-upload.jks and its password safely (gitignored)!"
  fi

  cat > "$KEYSTORE_PROPS" <<EOF
applicationId=$APP_ID
storeFile=lexora-upload.jks
storePassword=$STORE_PASS
keyAlias=lexora-upload
keyPassword=$STORE_PASS
EOF
  chmod 600 "$KEYSTORE_PROPS"
  echo "Wrote $KEYSTORE_PROPS (gitignored)."
fi

if [[ "$SKIP_BUILD" == "false" ]]; then
  echo "==> [4/4] Building Android native liblexora_ffi.so (16 KB aligned) + Kotlin bindings..."
  "$REPO_ROOT/scripts/build-android-libs.sh"
else
  echo "==> [4/4] Skipped native library build (--skip-build)."
fi

echo ""
echo "============================================================"
echo "Android local setup complete!"
echo "Next steps:"
echo "  1. Build signed Google Play App Bundle (.aab):"
echo "       ./scripts/build-android-release.sh --skip-rust"
echo "  2. Upload android/app/build/outputs/bundle/release/app-release.aab"
echo "     to Google Play Console (docs/PLAY_STORE_RELEASE.md)."
echo "============================================================"
