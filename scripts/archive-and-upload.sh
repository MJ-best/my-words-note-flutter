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
#   --skip-rust                Skip rebuilding LexoraCore.xcframework (still refreshes .xcodeproj)
#   --signed-archive           Sign during archive with Development profile (default: unsigned archive,
#                              re-signed with App Store Distribution during -exportArchive so no
#                              iOS App Development profile or physical iPhone is required)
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
SIGNED_ARCHIVE=false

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
    --signed-archive)
      SIGNED_ARCHIVE=true
      shift
      ;;
    -h|--help)
      sed -n '3,22p' "$0"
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
IOS_BUNDLE_ID="$(read_xcconfig_value "$LOCAL_XCCONFIG" "LEXORA_IOS_BUNDLE_ID")"
MACOS_BUNDLE_ID="$(read_xcconfig_value "$LOCAL_XCCONFIG" "LEXORA_MACOS_BUNDLE_ID")"
IOS_BUNDLE_ID="${IOS_BUNDLE_ID:-$BUNDLE_PREFIX}"
MACOS_BUNDLE_ID="${MACOS_BUNDLE_ID:-$BUNDLE_PREFIX}"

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

NEED_RUST_REBUILD=false
if [[ "$SKIP_RUST" == "false" || ! -d "$APPLE_DIR/LexoraCore.xcframework" ]]; then
  NEED_RUST_REBUILD=true
else
  GEN_HEADER="$APPLE_DIR/LexoraApp/Generated/lexora_ffiFFI.h"
  IOS_HEADER="$APPLE_DIR/LexoraCore.xcframework/ios-arm64/Headers/lexora_ffiFFI.h"
  MAC_HEADER="$APPLE_DIR/LexoraCore.xcframework/macos-arm64_x86_64/Headers/lexora_ffiFFI.h"
  if [[ -f "$GEN_HEADER" ]]; then
    if [[ ! -f "$IOS_HEADER" ]] || ! cmp -s "$GEN_HEADER" "$IOS_HEADER" || [[ ! -f "$MAC_HEADER" ]] || ! cmp -s "$GEN_HEADER" "$MAC_HEADER"; then
      echo "==> Detected outdated apple/LexoraCore.xcframework (FFI header changed since last Rust build)."
      echo "==> Rebuilding LexoraCore.xcframework automatically even though --skip-rust was passed..."
      NEED_RUST_REBUILD=true
    elif [[ -f "$APPLE_DIR/LexoraCore.xcframework/Info.plist" ]] && [[ -n "$(find "$REPO_ROOT/crates" "$REPO_ROOT/data/packs" -type f -newer "$APPLE_DIR/LexoraCore.xcframework/Info.plist" -print -quit 2>/dev/null)" ]]; then
      echo "==> Detected newer Rust core or Knowledge Pack sources than cached apple/LexoraCore.xcframework."
      echo "==> Rebuilding LexoraCore.xcframework automatically even though --skip-rust was passed..."
      NEED_RUST_REBUILD=true
    fi
  fi
fi

if [[ "$NEED_RUST_REBUILD" == "true" ]]; then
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

embed_archive_entitlements() {
  local archive_path="$1"
  local entitlements_path="$2"
  local rel_app_path=""
  if [[ -x /usr/libexec/PlistBuddy && -f "$archive_path/Info.plist" ]]; then
    rel_app_path="$(/usr/libexec/PlistBuddy -c "Print :ApplicationProperties:ApplicationPath" "$archive_path/Info.plist" 2>/dev/null || true)"
  fi
  local app_path="$archive_path/Products/${rel_app_path:-Applications/LEXORA.app}"
  if [[ -d "$app_path" && -f "$entitlements_path" ]]; then
    echo "==> Embedding entitlements into archived app (ad-hoc, re-signed for App Store at export)..."
    codesign --force --sign "-" --entitlements "$entitlements_path" "$app_path"
  fi
}

archive_target() {
  local label="$1"
  local scheme="$2"
  local destination="$3"
  local template="$4"
  local entitlements="$5"
  local bundle_id="$6"
  local archive_path="$ARCHIVE_DIR/${scheme}.xcarchive"
  local export_path="$EXPORT_DIR/${label}"
  local plist_path="$APPLE_DIR/Config/ExportOptions-${label}.local.plist"

  echo ""
  echo "==> Archiving $scheme ($destination, bundle: $bundle_id)..."
  rm -rf "$archive_path"

  if [[ "$SIGNED_ARCHIVE" == "true" ]]; then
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
      echo "Signed archive failed for $scheme ($bundle_id)." >&2
      echo "Tip: 기본 모드(--signed-archive 생략)로 실행하면 iOS 개발 프로파일/실기기 없이" >&2
      echo "     아카이브 후 -exportArchive 단계에서 App Store 배포 서명을 자동 수행합니다." >&2
      echo "============================================================" >&2
      return 1
    fi
  else
    # Build unsigned archive so Release archiving never blocks on missing iOS App Development
    # profiles or unregistered physical devices. Real App Store Distribution signing happens
    # in -exportArchive (or Xcode Organizer -> Distribute App).
    xcodebuild \
      -project "$APPLE_DIR/Lexora.xcodeproj" \
      -scheme "$scheme" \
      -configuration Release \
      -destination "$destination" \
      -archivePath "$archive_path" \
      DEVELOPMENT_TEAM="$TEAM_ID" \
      CODE_SIGNING_ALLOWED=NO \
      CODE_SIGNING_REQUIRED=NO \
      CODE_SIGN_IDENTITY="" \
      archive
    embed_archive_entitlements "$archive_path" "$entitlements"
  fi

  if [[ "$ARCHIVE_ONLY" == "true" ]]; then
    echo "==> Archive ready (skipped export): $archive_path"
  else
    if [[ "$DO_UPLOAD" == "true" ]]; then
      echo "==> Signing & uploading $scheme to App Store Connect..."
    else
      echo "==> Signing & exporting local App Store package for $scheme..."
    fi
    render_export_plist "$template" "$plist_path"
    rm -rf "$export_path"
    if ! xcodebuild \
      -exportArchive \
      -archivePath "$archive_path" \
      -exportPath "$export_path" \
      -exportOptionsPlist "$plist_path" \
      -allowProvisioningUpdates \
      ${AUTH_ARGS[@]+"${AUTH_ARGS[@]}"}; then
      echo "" >&2
      echo "============================================================" >&2
      echo "App Store export/upload failed for $scheme ($bundle_id)." >&2
      echo "Archive 자체는 성공했습니다: $archive_path" >&2
      echo "" >&2
      echo "아래 항목을 확인해 주세요:" >&2
      echo "  1) Xcode -> Settings -> Accounts에 유료 Apple Developer 계정이 로그인되어 있는지 확인" >&2
      echo "     (또는 apple/Config/.env.release에 Admin 권한 App Store Connect API Key 설정)" >&2
      echo "  2) https://developer.apple.com/account 에서 최신 개발자 약관 동의 및 멤버십 활성 확인" >&2
      echo "  3) https://developer.apple.com/account/resources/identifiers/list 에" >&2
      echo "     Bundle ID '$bundle_id' 등록 확인" >&2
      echo "  4) --upload 사용 시 https://appstoreconnect.apple.com 에서 앱 레코드가 먼저 생성되어 있어야 함" >&2
      echo "  5) 대안: Xcode Organizer에서 GUI로 배포 진행:" >&2
      echo "       open \"$archive_path\"" >&2
      echo "============================================================" >&2
      return 1
    fi
    if [[ "$DO_UPLOAD" == "true" ]]; then
      echo "==> Uploaded $scheme! Check TestFlight / App Store Connect in a few minutes."
    else
      echo "==> Archive ready: $archive_path"
      echo "==> Export ready:  $export_path"
    fi
  fi

  if [[ "$OPEN_ORGANIZER" == "true" ]]; then
    open "$archive_path"
  fi
}

if [[ "$PLATFORM" == "ios" || "$PLATFORM" == "all" ]]; then
  archive_target "iOS" "Lexora-iOS" "generic/platform=iOS" \
    "$APPLE_DIR/Config/ExportOptions-iOS.plist.template" \
    "$APPLE_DIR/Entitlements/Lexora-iOS.entitlements" \
    "$IOS_BUNDLE_ID"
fi

if [[ "$PLATFORM" == "macos" || "$PLATFORM" == "all" ]]; then
  archive_target "macOS" "Lexora-macOS" "generic/platform=macOS" \
    "$APPLE_DIR/Config/ExportOptions-macOS.plist.template" \
    "$APPLE_DIR/Entitlements/Lexora-macOS.entitlements" \
    "$MACOS_BUNDLE_ID"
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
