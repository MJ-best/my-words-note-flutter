# LEXORA — iOS & macOS App Store Release Guide

이 문서는 Mac에서 이 저장소를 로컬로 받아 **iPhone · iPad (iOS App Store)** 및 **Mac (Mac App Store)**에 빌드·서명·업로드·심사 제출하는 전체 절차를 안내합니다.

> App Store Connect 웹에 그대로 복사해 넣을 한국어/영어 소개문·키워드·심사 노트는 [docs/app-store/METADATA.md](app-store/METADATA.md)에 정리되어 있습니다.

---

## 1. 로컬 Mac 원스톱 초기 설정 (최초 1회)

Mac에 **Xcode 16+**와 **Rust (`rustup`)**가 설치되어 있어야 합니다.

```bash
git clone https://github.com/MJ-best/my-words-note-flutter.git
cd my-words-note-flutter

# 1) Rust Apple 타겟 설치 + XcodeGen 확인 + Local.xcconfig 대화형 생성 + XCFramework & Xcode 프로젝트 생성
./scripts/setup-macos-local.sh
```

실행 중 아래 2가지를 입력합니다 (`apple/Config/Local.xcconfig`에 저장되며 `.gitignore`로 커밋에서 제외됩니다):
- **`DEVELOPMENT_TEAM`**: Apple Developer Team ID (10자리, [Apple Developer Account → Membership details](https://developer.apple.com/account#MembershipDetailsCard)에서 확인)
- **`LEXORA_BUNDLE_ID_PREFIX`**: 본인 소유의 고유 Bundle ID (예: `com.mjbest.lexora`)
  - 기본 설정은 **Universal Purchase(통합 앱)**로 iOS(iPhone/iPad)와 macOS가 같은 Bundle ID를 공유합니다.
  - iOS와 macOS를 별도 앱으로 올리고 싶다면 질문에서 `y`를 선택하거나 `apple/Config/Local.xcconfig`에 `LEXORA_IOS_BUNDLE_ID` / `LEXORA_MACOS_BUNDLE_ID`를 따로 지정하세요.

---

## 2. 사전 작업 (웹 2곳, 최초 1회)

### 2-1. 개인정보처리방침 · 지원 페이지 활성화 (GitHub Pages)
1. GitHub 저장소 **Settings → Pages** 이동
2. **Build and deployment → Source**를 **GitHub Actions**로 선택
3. Actions 탭에서 `Deploy Support & Privacy Pages` 실행 확인 후 아래 URL이 열리는지 확인:
   - Support URL: `https://mj-best.github.io/my-words-note-flutter/`
   - Privacy Policy URL: `https://mj-best.github.io/my-words-note-flutter/privacy.html`

### 2-2. App Store Connect에 앱 레코드 생성
1. [App Store Connect](https://appstoreconnect.apple.com) → **Apps → + New App**
2. 플랫폼 선택: **iOS**와 **macOS** 함께 체크 (통합 앱 기준)
3. **Bundle ID**: 1단계에서 입력한 고유 Bundle ID 선택 (Xcode에서 한 번 열거나 Apple Developer Portal에서 먼저 등록하면 목록에 나타납니다)
4. **Name**: `LEXORA`, **SKU**: `LEXORA-APPLE-001`

---

## 3. Archive & TestFlight / App Store Connect 업로드

### 방법 A. 스크립트로 Archive 후 Xcode Organizer에서 업로드 (초회 배포 추천)

```bash
# iOS + macOS 모두 Release Archive 생성 후 Xcode Organizer 자동 열기
./scripts/archive-and-upload.sh --platform all --archive-only --open-organizer --skip-rust
```

> **참고**: `archive-and-upload.sh`는 기본적으로 아카이브 단계에서 개발 프로파일 서명을 생략(`CODE_SIGNING_ALLOWED=NO`)하고 권한(`.entitlements`)만 임시 포함(ad-hoc)한 뒤, **Xcode Organizer 또는 `-exportArchive` 단계에서 App Store Distribution 서명**을 수행합니다. 따라서 Apple Developer 계정에 실물 iPhone/iPad가 등록되지 않았거나 `iOS App Development` 프로파일이 없어도 에러 없이 아카이브할 수 있습니다.

Xcode Organizer가 열리면 각 Archive(`Lexora-iOS`, `Lexora-macOS`)에서:
1. **Validate App** 클릭 (서명·권한·아이콘·Privacy Manifest 사전 검증)
2. 이상 없으면 **Distribute App → App Store Connect → Upload** 클릭

### 방법 B. CLI에서 바로 App Store Connect 업로드

```bash
# Xcode에 Apple ID가 로그인되어 있는 경우 (또는 apple/Config/.env.release API Key 사용)
./scripts/archive-and-upload.sh --platform all --upload --skip-rust
```

- 다음 빌드를 올릴 때는 `--bump-build` 옵션을 추가하면 `apple/Config/Shared.xcconfig`의 `CURRENT_PROJECT_VERSION`이 자동으로 1 증가합니다.
- Apple ID 로그인 대신 App Store Connect API Key(`.p8`)로 업로드하려면 `cp apple/Config/release.env.example apple/Config/.env.release` 후 키 경로와 ID를 입력하세요 (`.gitignore` 처리됨).

### 방법 C. Xcode GUI에서 직접 Archive

```bash
open apple/Lexora.xcodeproj
```
- **iOS**: 상단 Scheme `Lexora-iOS` · Destination `Any iOS Device (arm64)` → 메뉴 `Product → Archive`
- **macOS**: 상단 Scheme `Lexora-macOS` · Destination `Any Mac (Apple Silicon, Intel)` → 메뉴 `Product → Archive`

---

## 4. App Store Connect 최종 심사 제출

1. 업로드 후 5~15분 뒤 App Store Connect → **TestFlight**에 빌드가 나타나면 실제 iPhone/Mac에서 1회 실행 테스트
2. **App Store** 탭에서 버전 `1.0.0` 준비:
   - [docs/app-store/METADATA.md](app-store/METADATA.md)의 한국어/영어 문구·키워드·URL·심사 노트 복사 붙여넣기
   - 스크린샷 업로드:
     - **iPhone 6.9"**: `docs/app-store/screenshots/iphone/01..05-*.png` (`1290×2796` RGB)
     - **iPad 13"**: `docs/app-store/screenshots/ipad/01..05-*.png` (`2064×2752` RGB)
     - **Mac**: `docs/app-store/screenshots/macos/01..05-*.png` (`2560×1600` RGB)
   - **Build** 섹션에서 방금 업로드한 iOS / macOS 빌드 선택
   - **App Privacy**에서 `Data Not Collected` 선택
3. **Add for Review → Submit to App Review** 클릭

---

## 5. 이미 반영된 App Store 심사 필수 항목

| 항목 | 상태 | 위치 |
| --- | --- | --- |
| **Privacy Manifest (`PrivacyInfo.xcprivacy`)** | 완료 | `apple/LexoraApp/Resources/PrivacyInfo.xcprivacy` (데이터 수집·추적 없음, SQLite 필수 API 사유 `C617.1`, `E174.1`, `CA92.1`) |
| **Mac App Store App Sandbox** | 완료 | `apple/Entitlements/Lexora-macOS.entitlements` (`app-sandbox = true`, `files.user-selected.read-write = true`, 불필요한 네트워크 권한 제외) |
| **Mac App Store 카테고리** | 완료 | `LSApplicationCategoryType = public.app-category.reference` (`apple/project.yml`) |
| **수출 규정 암호화 면제 (`ITSAppUsesNonExemptEncryption`)** | 완료 | `false` 설정 (로컬 SHA-256 무결성 해시만 사용) |
| **공식 앱 아이콘 (iOS 1024px + macOS 16~1024px 불투명 RGB)** | 완료 | `assets/lexora-logo-1024.png` → `apple/LexoraApp/Resources/Assets.xcassets/AppIcon.appiconset/` |
| **유니버설 바이너리 & 통합 앱(Universal Purchase) 지원** | 완료 | iOS(iPhone+iPad arm64), macOS(Apple Silicon + Intel Universal), `Shared.xcconfig` |
| **커스텀 문서 형식 선언** | 완료 | `com.lexora.backup` (`.lexora-backup.json`), `com.lexora.pack` (`.lexora-pack.json`) |
| **App Store 스크린샷 15장** | 완료 | `docs/app-store/screenshots/{iphone,ipad,macos}/` (`python3 scripts/generate_appstore_screenshots.py`로 재생성 가능) |
| **개인정보처리방침 & 지원 웹페이지** | 완료 | `docs/site/{index.html,privacy.html}` + `.github/workflows/pages.yml` |
| **로컬 빌드·서명·업로드 스크립트** | 완료 | `scripts/setup-macos-local.sh`, `scripts/archive-and-upload.sh`, `apple/Config/ExportOptions-*.plist.template` |

> Android (Google Play Store) 배포 가이드는 [docs/PLAY_STORE_RELEASE.md](PLAY_STORE_RELEASE.md)를 참고하세요.

