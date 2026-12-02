# LEXORA — Local-first Interpreter Knowledge Assistant

> **The interpreter thinks. The system connects.**

LEXORA는 통역사가 전문 용어, 약어, 다의어, 맥락별 번역 후보, 개념 간 관계를 **100% 오프라인 로컬 환경**에서 즉시 검색하고, 회의 PDF 자료를 가져오면 자동으로 지식 그래프를 구축·연결해 주는 **로컬 기반 지식 보조 엔진**입니다.

- **Zero-Input / Zero-Classification / Zero-Linking**: 수동 단어장·노드 입력이나 그래프 관리 없이 검색과 PDF 가져오기만으로 지식이 축적됩니다.
- **Local-First + 파일 기반 백업**: 별도의 클라우드 DB나 로그인 없이 기기 내부 SQLite + FTS5에 저장되며, SHA-256 검증된 `.lexora-backup.json` 파일(또는 SQLite 스냅샷)을 **iCloud Drive / Google Drive**로 내보내고 복원할 수 있습니다.
- **Rust Core + Native Apple & Android**: 핵심 검색·그래프·온톨로지·PDF 추출 엔진은 Rust(`lexora-core`)로 구현하고, UniFFI(`lexora-ffi`)를 통해 **Apple SwiftUI (`apple/` — iPhone · iPad · Mac)**와 **Android Jetpack Compose (`android/` — Google Play)**에 연결합니다.

---

## 프로젝트 구조

```text
├── Cargo.toml                           # Rust Workspace
├── crates/
│   ├── lexora-core/                     # 핵심 지식 그래프·온톨로지·검색·오프라인 PDF 추출·백업 엔진
│   │   ├── src/storage/                 # SQLite + FTS5 스키마, 마이그레이션, 무결성 검사
│   │   ├── src/ontology.rs              # 온톨로지 규칙, 도메인/노드 유형 오프라인 분류기
│   │   ├── src/search.rs                # 통합 검색 (Exact, Alias, Acronym, Prefix, FTS5, 다의어, 가중 랭킹)
│   │   ├── src/graph.rs                 # 순환 안전 BFS 그래프 탐색, 온톨로지 스냅샷, 핵심 관계 우선 노출
│   │   ├── src/preference.rs            # 개인 선호 번역 (공식/검증 번역과 분리)
│   │   ├── src/ingest/                  # 100% 오프라인 PDF/TXT 추출 + 보수적 Entity Resolution
│   │   ├── src/pack.rs                  # 멱등 JSON Knowledge Pack 로더
│   │   ├── src/backup.rs                # SHA-256 검증 포터블 백업/복원 & SQLite 스냅샷
│   │   └── tests/integration_tests.rs   # 전체 PRD 인수 기준 통합 테스트
│   ├── lexora-cli/                      # Phase 0 검증용 CLI 및 대화형 Lookup REPL (`lexora`)
│   └── lexora-ffi/                      # UniFFI Swift(iOS/macOS) + Kotlin(Android) 브리지
├── data/
│   ├── ontology/default_ontology.json   # 기본 온톨로지 스키마 (12 NodeType, 15 Domain, 10 RelationType)
│   └── packs/                           # 기본 Knowledge Packs (총 119개 검증 개념)
│       ├── tech_networking_ai.json      # IT·네트워크·AI·비즈니스 핵심 개념 & 다의어
│       ├── medical_interpreting.json    # 기존 의료 통역 팩 이식 (ko·en·ja·ru, 53개 개념)
│       └── legal_interpreting.json      # 기존 법률 통역 팩 이식 (ko·en·ja·ru, 45개 개념)
├── apple/                               # iOS · iPadOS · macOS 멀티플랫폼 SwiftUI 앱 (App Store)
│   ├── project.yml                      # XcodeGen 설정 (Universal Purchase, Automatic Signing)
│   ├── Config/                          # Shared.xcconfig, Local.xcconfig.example, ExportOptions 템플릿
│   ├── Entitlements/                    # iOS & macOS(App Sandbox) 권한 설정
│   └── LexoraApp/                       # SwiftUI + 미니멀 Concept Graph/Sense Fork, AppIcon, PrivacyInfo
├── android/                             # Android Material 3 Jetpack Compose 앱 (Google Play, API 35, 16KB 정렬)
│   ├── keystore.properties.example      # Google Play 업로드 키스토어 설정 예시 (gitignored)
│   └── app/                             # Compose UI + 미니멀 Graph/Sense Fork, UniFFI Kotlin, Adaptive Icon
├── docs/
│   ├── APP_STORE_RELEASE.md             # Apple iOS/iPadOS/macOS 배포 가이드 & docs/app-store/
│   ├── PLAY_STORE_RELEASE.md            # Android Google Play 배포 가이드 & docs/play-store/
│   ├── site/                            # GitHub Pages 지원 & 개인정보처리방침 정적 사이트
│   ├── PRD_LEXORA.md                    # LEXORA PRD v0.1 요약
│   ├── RUST_CORE_DESIGN.md              # Rust Core Engine 상세 설계서
│   └── KNOWLEDGE_PACK_SPEC.md           # 외부 도메인 단어 수집기용 Knowledge Pack JSON 규격
├── scripts/
│   ├── setup-macos-local.sh             # macOS 로컬 원스톱 Apple 설정 & XCFramework 빌드
│   ├── archive-and-upload.sh            # iOS + macOS Release Archive & App Store Connect 업로드
│   ├── setup-android-local.sh           # Android 로컬 원스톱 키스토어 생성 & NDK 빌드
│   ├── build-android-libs.sh            # Android 16KB 정렬 Rust .so 크로스 컴파일 & Kotlin 바인딩
│   ├── build-android-release.sh         # Google Play 서명 App Bundle (.aab) 빌드
│   └── generate_appstore_screenshots.py # Apple & Google Play 스토어 스크린샷·피처 그래픽 생성
├── legacy-web/                          # 기존 Next.js + Firebase (Nuance Graph) 아카이브
└── legacy-flutter/                      # 기존 Flutter 앱 아카이브
```

---

## 빠른 시작 (Phase 0: Rust Core + CLI)

### 1. 테스트 실행

```bash
cargo test --workspace
```

### 2. 로컬 DB 초기화 및 기본 Knowledge Pack 로드

```bash
cargo run -p lexora-cli -- --db ./my-lexora.db init
```

### 3. 즉시 오프라인 검색 (Lookup)

```bash
# 약어 검색 (ECMP -> Equal-Cost Multi-Path, 한국어 번역, 관련 개념)
cargo run -p lexora-cli -- --db ./my-lexora.db search ECMP

# 다의어 검색 (Alignment -> AI/ML, Business, Engineering, General 분리 표시)
cargo run -p lexora-cli -- --db ./my-lexora.db search Alignment
cargo run -p lexora-cli -- --db ./my-lexora.db search Alignment --domain Business

# 기존 의료·법률 다국어 팩 검색 (ko · en · ja · ru)
cargo run -p lexora-cli -- --db ./my-lexora.db search painkiller
cargo run -p lexora-cli -- --db ./my-lexora.db search defendant

# 개념 상세 및 관계 탐색 (기본 상위 6개 / --expand로 전체)
cargo run -p lexora-cli -- --db ./my-lexora.db concept ECMP --expand

# 대화형 즉시 검색 셸 (REPL)
cargo run -p lexora-cli -- --db ./my-lexora.db repl
```

### 4. 회의 PDF / 문서 오프라인 자동 분석

```bash
cargo run -p lexora-cli -- --db ./my-lexora.db ingest ./meeting-brief.pdf --title "Q4 Tech Sync"
cargo run -p lexora-cli -- --db ./my-lexora.db docs list
cargo run -p lexora-cli -- --db ./my-lexora.db docs show <document-id>
cargo run -p lexora-cli -- --db ./my-lexora.db docs delete <document-id>
```

### 5. 개인 선호 번역 지정 & 외부 도메인 팩 가져오기

```bash
# 개인 선호 번역 지정 (검증 출처 보존)
cargo run -p lexora-cli -- --db ./my-lexora.db prefer Deployment ko 전개 --domain Business

# 별도 단어 수집기가 생성한 도메인 Knowledge Pack 가져오기
cargo run -p lexora-cli -- --db ./my-lexora.db pack ./custom_domain.lexora-pack.json
```

### 6. 로컬 백업 및 복원 (iCloud Drive / Google Drive 보관용)

```bash
# SHA-256 검증 가능한 포터블 백업 내보내기
cargo run -p lexora-cli -- --db ./my-lexora.db backup export ./lexora-backup.lexora-backup.json

# 무결성 검증
cargo run -p lexora-cli -- --db ./my-lexora.db backup verify ./lexora-backup.lexora-backup.json

# 다른 기기 / 새 DB로 원자적 복원
cargo run -p lexora-cli -- --db ./restored.db backup restore ./lexora-backup.lexora-backup.json
```

---

## iOS & macOS App Store 빌드 가이드 (macOS)

1. Rust Apple 타깃 및 XcodeGen 설치:
   ```bash
   brew install xcodegen
   rustup target add aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios \
                     aarch64-apple-darwin x86_64-apple-darwin
   ```
2. Apple Developer Team 설정:
   ```bash
   cp apple/Config/Local.xcconfig.example apple/Config/Local.xcconfig
   ```
3. iOS + macOS 통합 `LexoraCore.xcframework`, Swift 바인딩, `apple/Lexora.xcodeproj` 일괄 생성:
   ```bash
   ./scripts/build-apple-xcframework.sh
   open apple/Lexora.xcodeproj
   ```
4. Xcode에서 `Lexora-iOS` 또는 `Lexora-macOS` 스킴으로 실행하거나 `Product → Archive`로 App Store Connect / TestFlight에 업로드합니다.

---

## 문서

- [docs/RUST_CORE_DESIGN.md](docs/RUST_CORE_DESIGN.md) — DDD 아키텍처, SQLite FTS5 스키마, 온톨로지, 랭킹 수식, 보수적 Entity Resolution 정책, 백업 규격, UniFFI API
- [docs/APP_STORE_RELEASE.md](docs/APP_STORE_RELEASE.md) — iOS & macOS App Store 제출·심사 체크리스트
- [docs/KNOWLEDGE_PACK_SPEC.md](docs/KNOWLEDGE_PACK_SPEC.md) — 외부 도메인 단어 수집기 연동용 Knowledge Pack JSON 규격
- [docs/PRD_LEXORA.md](docs/PRD_LEXORA.md) — LEXORA 제품 요구사항 요약
