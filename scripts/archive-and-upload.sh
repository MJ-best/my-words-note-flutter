#!/usr/bin/env bash
set -euo pipefail

# Archive, export, and optionally upload LEXORA (iOS + macOS) to App Store Connect.
# Usage:
#   ./scripts/archive-and-upload.sh [options]
#
# Options:
#   --platform ios|macos|all   Target platform(s) to archive (default: all)
#   --upload                   Upload directly to App Store Connect (TestFlight)
#   --archive-only             Build .xcarchive without running -exportArchive (for Xcode Organizer)
#   --open-organizer           Open generated .xcarchive(s) in Xcode Organizer
#   --bump-build               Increment CURRENT_PROJECT_VERSION in apple/Config/Shared.xcconfig
#   --skip-rust                Skip rebuilding LexoraCore.xcframework & Lexora.xcodeproj
#
# Optional App Store Connect API Key auth (instead of Xcode Apple ID login):
#   Copy apple/Config/release.env.example to apple/Config/.env.release and fill in
#   ASC_KEY_ID, ASC_ISSUER_ID, and ASC_KEY_PATH.

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APPLE_DIR="$REPO_ROOT/apple"
LOCAL_XCCONFIG="$APPLE_DIR/Config/Local.xcconfig"
SHARED_XCCONFIG="$APPLE_DIR/Config/Shared.xcconfig"
ENV_RELEASE="$APPLE_DIR/Config/.env.release"
ARCHIVE_DIR="$APPLE_DIR/build/archives"
EXPORT_DIR="$APPLE_DIR/build/export"

PLATFORM="all"
DO_UPLOAD=false
ARCHIVE_ONLY=false
OPEN_ORGANIZER=false
BUMP_BUILD=false
SKIP_RUST=false

while [[ $# -gt 0 ]]; do
  case "$1" in
    --platform)
      PLATFORM="${2:-}"
      shift 2
      ;;
    --upload)
      DO_UPLOAD=true
      shift
      ;;
    --archive-only)
      ARCHIVE_ONLY=true
      shift
      ;;
    --open-organizer)
      OPEN_ORGANIZER=true
      shift
      ;;
    --bump-build)
      BUMP_BUILD=true
      shift
      ;;
    --skip-rust)
      SKIP_RUST=true
      shift
      ;;
    -h|--help)
      sed -n '3,19p' "$0"
      exit 0
      ;;
    *)
      echo "Unknown option: $1" >&2
      exit 1
      ;;
  esac
done

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "Error: Archive & App Store upload must be run on macOS." >&2
  exit 1
fi

if [[ "$PLATFORM" != "ios" && "$PLATFORM" != "macos" && "$PLATFORM" != "all" ]]; then
  echo "Error: --platform must be one of: ios, macos, all" >&2
  exit 1
fi

if [[ ! -f "$LOCAL_XCCONFIG" ]]; then
  echo "Error: $LOCAL_XCCONFIG not found. Run ./scripts/setup-macos-local.sh first." >&2
  exit 1
fi

read_xcconfig_value() {
  local file="$1"
  local key="$2"
  python3 - "$file" "$key" <<'PY'
import re, sys
path, key = sys.argv[1], sys.argv[2]
val = ""
with open(path, encoding="utf-8") as f:
    for line in f:
        line = line.split("//", 1)[0].strip()
        m = re.match(rf"^{re.escape(key)}\s*=\s*(.+)$", line)
        if m:
            val = m.group(1).strip()
print(val)
PY
}

TEAM_ID="$(read_xcconfig_value "$LOCAL_XCCONFIG" "DEVELOPMENT_TEAM")"
BUNDLE_PREFIX="$(read_xcconfig_value "$LOCAL_XCCONFIG" "LEXORA_BUNDLE_ID_PREFIX")"

if [[ -z "$TEAM_ID" || "$TEAM_ID" == "YOUR_APPLE_TEAM_ID" ]]; then
  echo "Error: Set a valid DEVELOPMENT_TEAM in $LOCAL_XCCONFIG." >&2
  exit 1
fi

if [[ -z "$BUNDLE_PREFIX" || "$BUNDLE_PREFIX" == "com.yourname.lexora" || "$BUNDLE_PREFIX" == "com.lexora.app" ]]; then
  echo "Error: Set your own unique LEXORA_BUNDLE_ID_PREFIX in $LOCAL_XCCONFIG." >&2
  exit 1
fi

if [[ -f "$ENV_RELEASE" ]]; then
  echo "==> Loading App Store Connect API Key config from apple/Config/.env.release"
  # shellcheck disable=SC1090
  source "$ENV_RELEASE"
fi

AUTH_ARGS=()
if [[ -n "${ASC_KEY_ID:-}" && -n "${ASC_ISSUER_ID:-}" && -n "${ASC_KEY_PATH:-}" ]]; then
  if [[ ! -f "$ASC_KEY_PATH" ]]; then
    echo "Error: ASC_KEY_PATH not found: $ASC_KEY_PATH" >&2
    exit 1
  fi
  AUTH_ARGS=(
    -authenticationKeyPath "$ASC_KEY_PATH"
    -authenticationKeyID "$ASC_KEY_ID"
    -authenticationKeyIssuerID "$ASC_ISSUER_ID"
  )
  echo "==> Using App Store Connect API Key ($ASC_KEY_ID)"
else
  echo "==> Using Xcode signed-in Apple Developer account (add apple/Config/.env.release to use API Key auth)"
fi

if [[ "$BUMP_BUILD" == "true" ]]; then
  NEW_BUILD="$(python3 - "$SHARED_XCCONFIG" <<'PY'
import re, sys
path = sys.argv[1]
text = open(path, encoding="utf-8").read()
def inc(m):
    return f"{m.group(1)}{int(m.group(2)) + 1}"
new_text, count = re.subn(r"^(CURRENT_PROJECT_VERSION\s*=\s*)(\d+)", inc, text, flags=re.M)
if count != 1:
    sys.exit("Failed to locate CURRENT_PROJECT_VERSION")
open(path, "w", encoding="utf-8").write(new_text)
m = re.search(r"^CURRENT_PROJECT_VERSION\s*=\s*(\d+)", new_text, flags=re.M)
print(m.group(1))
PY
)"
  echo "==> Bumped CURRENT_PROJECT_VERSION to $NEW_BUILD in apple/Config/Shared.xcconfig"
fi

if [[ "$SKIP_RUST" == "false" || ! -d "$APPLE_DIR/LexoraCore.xcframework" ]]; then
  echo "==> Building LexoraCore.xcframework and regenerating Lexora.xcodeproj..."
  "$REPO_ROOT/scripts/build-apple-xcframework.sh"
elif command -v xcodegen >/dev/null 2>&1; then
  echo "==> Regenerating apple/Lexora.xcodeproj from apple/project.yml..."
  (cd "$APPLE_DIR" && xcodegen generate)
fi

mkdir -p "$ARCHIVE_DIR" "$EXPORT_DIR"

DESTINATION_MODE="export"
if [[ "$DO_UPLOAD" == "true" ]]; then
  DESTINATION_MODE="upload"
fi

render_export_plist() {
  local template="$1"
  local output="$2"
  python3 - "$template" "$output" "$TEAM_ID" "$DESTINATION_MODE" <<'PY'
import sys
src, dst, team, dest = sys.argv[1:]
content = open(src, encoding="utf-8").read()
content = content.replace("__DEVELOPMENT_TEAM__", team).replace("__DESTINATION__", dest)
open(dst, "w", encoding="utf-8").write(content)
PY
}

archive_target() {
  local label="$1"
  local scheme="$2"
  local destination="$3"
  local template="$4"
  local archive_path="$ARCHIVE_DIR/${scheme}.xcarchive"
  local export_path="$EXPORT_DIR/${label}"
  local plist_path="$APPLE_DIR/Config/ExportOptions-${label}.local.plist"

  echo ""
  echo "==> Archiving $scheme ($destination)..."
  rm -rf "$archive_path"
  if ! xcodebuild \
    -project "$APPLE_DIR/Lexora.xcodeproj" \
    -scheme "$scheme" \
    -configuration Release \
    -destination "$destination" \
    -archivePath "$archive_path" \
    DEVELOPMENT_TEAM="$TEAM_ID" \
    CODE_SIGN_STYLE=Automatic \
    -allowProvisioningUpdates \
    -allowProvisioningDeviceRegistration \
    ${AUTH_ARGS[@]+"${AUTH_ARGS[@]}"} \
    archive; then
    echo "" >&2
    echo "============================================================" >&2
    echo "Archive failed for $scheme ($BUNDLE_PREFIX)." >&2
    echo "If the error says 'No profiles ... were found', check:" >&2
    echo "  1) Xcode -> Settings -> Accounts에 Apple Developer 계정이 로그인되어 있는지 확인" >&2
    echo "  2) open apple/Lexora.xcodeproj 실행 -> 타겟 '$scheme' -> Signing & Capabilities에서" >&2
    echo "     'Automatically manage signing' 체크 및 Team 선택 후 프로파일 자동 생성 확인" >&2
    echo "  3) iOS 개발 프로파일 생성을 위해 Apple Developer 계정에 iPhone/iPad가 최소 1대 등록되어 있는지 확인" >&2
    echo "     (또는 Xcode GUI에서 Product -> Archive를 직접 실행)" >&2
    echo "============================================================" >&2
    return 1
  fi

  if [[ "$ARCHIVE_ONLY" == "true" ]]; then
    echo "==> Archive ready (skipped export): $archive_path"
  elif [[ "$DO_UPLOAD" == "true" ]]; then
    echo "==> Uploading $scheme to App Store Connect..."
    render_export_plist "$template" "$plist_path"
    rm -rf "$export_path"
    xcodebuild \
      -exportArchive \
      -archivePath "$archive_path" \
      -exportPath "$export_path" \
      -exportOptionsPlist "$plist_path" \
      -allowProvisioningUpdates \
      ${AUTH_ARGS[@]+"${AUTH_ARGS[@]}"}
    echo "==> Uploaded $scheme! Check TestFlight / App Store Connect in a few minutes."
  else
    echo "==> Exporting local App Store package for $scheme..."
    render_export_plist "$template" "$plist_path"
    rm -rf "$export_path"
    xcodebuild \
      -exportArchive \
      -archivePath "$archive_path" \
      -exportPath "$export_path" \
      -exportOptionsPlist "$plist_path" \
      -allowProvisioningUpdates \
      ${AUTH_ARGS[@]+"${AUTH_ARGS[@]}"}
    echo "==> Archive ready: $archive_path"
    echo "==> Export ready:  $export_path"
  fi

  if [[ "$OPEN_ORGANIZER" == "true" ]]; then
    open "$archive_path"
  fi
}

if [[ "$PLATFORM" == "ios" || "$PLATFORM" == "all" ]]; then
  archive_target "iOS" "Lexora-iOS" "generic/platform=iOS" "$APPLE_DIR/Config/ExportOptions-iOS.plist.template"
fi

if [[ "$PLATFORM" == "macos" || "$PLATFORM" == "all" ]]; then
  archive_target "macOS" "Lexora-macOS" "generic/platform=macOS" "$APPLE_DIR/Config/ExportOptions-macOS.plist.template"
fi

echo ""
echo "============================================================"
if [[ "$DO_UPLOAD" == "true" ]]; then
  echo "Upload finished! Open https://appstoreconnect.apple.com to verify TestFlight processing & submit for App Review."
else
  echo "Archive & local export finished!"
  echo "To upload via Xcode Organizer GUI:"
  [[ "$PLATFORM" == "ios" || "$PLATFORM" == "all" ]] && echo "  open $ARCHIVE_DIR/Lexora-iOS.xcarchive"
  [[ "$PLATFORM" == "macos" || "$PLATFORM" == "all" ]] && echo "  open $ARCHIVE_DIR/Lexora-macOS.xcarchive"
  echo "Or upload directly from CLI:"
  echo "  ./scripts/archive-and-upload.sh --platform $PLATFORM --upload --skip-rust"
fi
echo "============================================================"
