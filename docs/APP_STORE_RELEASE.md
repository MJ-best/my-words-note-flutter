# LEXORA — iOS & macOS App Store Release Guide

이 문서는 **LEXORA**를 iPhone/iPad (iOS App Store) 및 Mac (Mac App Store)에 빌드·테스트·심사 제출하기 위한 체크리스트입니다.

---

## 1. 사전 준비 (macOS 개발 머신)

1. **Xcode 16+**, **Rust (rustup)**, **XcodeGen** 설치:
   ```bash
   brew install xcodegen
   rustup target add \
     aarch64-apple-ios \
     aarch64-apple-ios-sim \
     x86_64-apple-ios \
     aarch64-apple-darwin \
     x86_64-apple-darwin
   ```
2. **Apple Developer 서명 설정**:
   ```bash
   cp apple/Config/Local.xcconfig.example apple/Config/Local.xcconfig
   ```
   `apple/Config/Local.xcconfig`에 본인의 `DEVELOPMENT_TEAM`과 `LEXORA_BUNDLE_ID_PREFIX`를 입력합니다 (`.gitignore`에 등록되어 커밋되지 않습니다).
3. **XCFramework + Swift 바인딩 + Xcode 프로젝트 일괄 생성**:
   ```bash
   ./scripts/build-apple-xcframework.sh
   open apple/Lexora.xcodeproj
   ```

---

## 2. 이미 반영된 App Store 심사 필수 항목

| 항목 | 상태 | 위치 |
| --- | --- | --- |
| **Privacy Manifest (`PrivacyInfo.xcprivacy`)** | 완료 | `apple/LexoraApp/Resources/PrivacyInfo.xcprivacy` (데이터 수집·추적 없음, SQLite 필수 API 사유 `C617.1`, `E174.1`, `CA92.1` 명시) |
| **Mac App Store App Sandbox** | 완료 | `apple/Entitlements/Lexora-macOS.entitlements` (`app-sandbox = true`, `files.user-selected.read-write = true`, 불필요한 네트워크 권한 제외) |
| **Mac App Store 카테고리** | 완료 | `LSApplicationCategoryType = public.app-category.reference` (`apple/project.yml`) |
| **수출 규정 암호화 면제 (`ITSAppUsesNonExemptEncryption`)** | 완료 | `false` 설정 (로컬 무결성 SHA-256 해시만 사용하므로 매 빌드 암호화 질의 생략) |
| **앱 아이콘 (iOS 1024px + macOS 16~1024px 불투명 PNG)** | 완료 | `apple/LexoraApp/Resources/Assets.xcassets/AppIcon.appiconset/` |
| **유니버설 바이너리** | 완료 | iOS(iPhone+iPad arm64), macOS(Apple Silicon + Intel Universal) |
| **커스텀 문서 형식 선언** | 완료 | `com.lexora.backup` (`.lexora-backup.json`), `com.lexora.pack` (`.lexora-pack.json`) |

---

## 3. Xcode Archive & TestFlight / App Store Connect 업로드

1. **iOS 빌드**:
   - Scheme: `Lexora-iOS`, Destination: `Any iOS Device (arm64)`
   - 메뉴 `Product → Archive` → Organizer에서 **Validate App** → **Distribute App → App Store Connect**
2. **macOS 빌드**:
   - Scheme: `Lexora-macOS`, Destination: `Any Mac (Apple Silicon, Intel)`
   - 메뉴 `Product → Archive` → Organizer에서 **Validate App** → **Distribute App → App Store Connect**
3. **버전/빌드 번호 갱신**: `apple/Config/Shared.xcconfig`의 `MARKETING_VERSION`과 `CURRENT_PROJECT_VERSION`을 올립니다.

---

## 4. App Store Connect 메타데이터 초안

### 앱 이름 & 부제목
- **Name**: `LEXORA`
- **Subtitle (KR)**: `통역사를 위한 오프라인 지식 엔진`
- **Subtitle (EN)**: `Offline Interpreter Knowledge Base`
- **Primary Category**: `Reference` (참고) / **Secondary**: `Productivity` (생산성)
- **Age Rating**: `4+`

### 앱 개인정보 보호 (Privacy Nutrition Label)
- **Data Not Collected (데이터를 수집하지 않음)** 선택 — 모든 지식 그래프, 검색 기록, 선호 번역, PDF 분석은 100% 기기 로컬 SQLite에서 실행되며 외부 서버로 전송되지 않습니다. (사용자가 직접 `Export Backup`으로 iCloud Drive 또는 Google Drive에 저장하는 파일은 사용자 본인 저장소로만 내보내집니다.)

### App Review Notes (심사팀 안내 문구 예시)
> LEXORA is a 100% offline, local-first knowledge assistant for professional interpreters.
> - No account, sign-in, or network connection is required.
> - Built-in verified Knowledge Packs (IT/Networking/AI, Medical, Legal) load automatically on first launch.
> - Try searching `ECMP`, `RDMA`, `Alignment`, `defendant`, or `painkiller` in the Lookup tab to see instant offline lookup, polysemy disambiguation, contextual translation candidates, and concept relationships.
> - You can import any text-layer PDF in the Documents tab to test offline terminology/acronym extraction, or import/export portable `.lexora-backup.json` backups and `.lexora-pack.json` packs in Settings.

### 제출 전 스크린샷 준비
- **iPhone 6.9" / 6.7"** (필수): Lookup (`ECMP` / `Alignment` 다의어), Concept Detail (선호 표현 + 관계 + 출처), Documents (PDF 분석), Settings (로컬 백업)
- **iPad 13"** (iPad 지원 시 필수)
- **macOS 1280×800 / 2560×1600** (Mac App Store 필수): NavigationSplitView + Lookup + Concept Detail

## App Store 스크린샷 / 아이콘

- 로고 원본: `assets/lexora-logo-1024.png` (제공된 로고 기반, 불투명 RGB) → `AppIcon.appiconset` 전체 크기에 반영
- 스크린샷: `docs/app-store/screenshots/{iphone,ipad,macos}/` (각 5장)
  - iPhone 6.9": 1290×2796 · iPad 13": 2064×2752 · macOS: 2560×1600 (모두 RGB, 알파 없음)
- 재생성: `python3 scripts/generate_appstore_screenshots.py` (google-chrome + Pillow 필요, 크기·모드 자동 검증)
