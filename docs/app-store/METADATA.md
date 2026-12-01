# LEXORA — App Store Connect 복붙용 메타데이터 (v1.0.0)

App Store Connect에 앱을 등록할 때 아래 항목을 그대로 복사해 입력할 수 있습니다.
모든 글자 수 제한(Name ≤ 30, Subtitle ≤ 30, Promotional Text ≤ 170, Keywords ≤ 100)을 검증했습니다.

---

## 1. 앱 기본 정보 (App Information)

| 항목 | 입력값 |
| --- | --- |
| **App Name** | `LEXORA` |
| **Primary Language** | `Korean` (또는 `English (U.S.)`) |
| **SKU** | `LEXORA-APPLE-001` |
| **Bundle ID** | 본인이 `apple/Config/Local.xcconfig`에 설정한 고유 ID (예: `com.mjbest.lexora`) |
| **Primary Category** | `Reference` (참고) |
| **Secondary Category** | `Productivity` (생산성) |
| **Content Rights** | 제3자 저작권을 침해하는 콘텐츠 없음 (`No`) |
| **Age Rating** | `4+` (모든 항목 `None / No`) |

---

## 2. 필수 URL (GitHub Pages 활성화 시)

> GitHub 저장소 **Settings → Pages → Build and deployment → Source: GitHub Actions**로 설정하면 `.github/workflows/pages.yml`이 아래 URL에 자동 배포합니다.

- **Support URL**: `https://mj-best.github.io/my-words-note-flutter/`
- **Privacy Policy URL**: `https://mj-best.github.io/my-words-note-flutter/privacy.html`

---

## 3. 한국어 (Korean) 스토어 문구

### Name (6 / 30자)
```text
LEXORA
```

### Subtitle (23 / 30자)
```text
통역사를 위한 오프라인 전문용어 지식 엔진
```

### Promotional Text (78 / 170자)
```text
약어·다의어·맥락별 번역 후보와 회의 PDF 자동 용어 추출까지. 계정과 인터넷 없이 기기 안에서 즉시 작동하는 통역사 전용 로컬 지식 엔진.
```

### Keywords (58 / 100자)
```text
통역,통역사,전문용어,용어집,번역,약어,오프라인사전,PDF,지식그래프,회의통역,의료통역,법률통역,IT용어
```

### Description
```text
통역사는 통역에 집중하세요. 지식의 연결과 정리는 LEXORA가 합니다.

LEXORA는 국제회의, 기술 발표, 의료·법률 통역 현장에서 전문 용어, 약어, 분야별 다의어, 맥락별 번역 후보, 개념 간 관계를 인터넷 없이 즉시 찾아볼 수 있는 로컬 우선(Local-first) 지식 보조 앱입니다.

■ 주요 기능
• 약어·전문용어 즉시 오프라인 검색
  ECMP, RDMA 같은 약어부터 한국어·영어·일본어·러시아어 다국어 표현까지 한 번의 검색으로 정의, 번역, 관련 개념을 확인합니다.

• 분야별 다의어 자동 분리
  Alignment(AI 가치 정렬 / 비즈니스 정합성 / 공학 축 맞춤), defendant(형사 피고인 / 민사 피고)처럼 상황에 따라 달라지는 의미를 도메인별로 구분해 보여줍니다.

• 맥락별 번역 후보 & 나만의 선호 표현(★)
  환자 설명용 vs 의료진용, 기술 문서 vs 구두 발표 등 상황에 맞는 번역 후보를 비교하고, 내가 선호하는 표현을 ★로 저장할 수 있습니다. 개인 선호 표현은 원본 검증 출처를 덮어쓰지 않고 안전하게 분리 보관됩니다.

• 회의 PDF 오프라인 자동 용어 추출
  회의 발표 자료 PDF를 가져오기만 하면 약어와 핵심 전문 용어를 기기 내부에서 자동 추출하고 기존 지식 그래프와 연결합니다. 문서는 기기 밖으로 전송되지 않습니다.

• 100% 로컬 저장 & iCloud Drive / Google Drive 파일 백업
  회원가입, 로그인, 클라우드 서버가 필요 없습니다. 모든 데이터는 기기 내부 SQLite 데이터베이스에 저장되며, SHA-256 무결성이 검증된 백업 파일(.lexora-backup.json)을 iCloud Drive나 Google Drive에 직접 보관·복원할 수 있습니다.

• 외부 도메인 지식 팩(.json) 확장
  기본 내장된 IT/네트워킹/AI · 의료 · 법률 검증 팩 외에, 추가 분야의 LEXORA JSON 지식 팩을 앱 업데이트 없이 바로 가져올 수 있습니다.

■ iPhone · iPad · Mac 완벽 지원
iPhone과 iPad의 빠른 한 손 검색, Mac의 사이드바 및 단축키(⌘K 즉시 검색, ⌘I PDF 가져오기)로 통역 준비부터 현장 조회까지 끊김 없이 이어집니다.
```

### What's New in Version 1.0.0
```text
LEXORA 첫 정식 버전이 출시되었습니다.
• 오프라인 통합 검색 (약어 · 다국어 별칭 · 분야별 다의어 자동 분리)
• 맥락별 번역 후보, ★ 개인 선호 표현, 개념 관계 탐색 및 출처 표시
• 회의 PDF 100% 오프라인 자동 용어 추출
• 기본 검증 지식 팩 3종 내장 (IT/네트워킹/AI · 의료 · 법률)
• iCloud Drive / Google Drive 로컬 파일 백업·복원 및 외부 지식 팩(.json) 가져오기
```

---

## 4. English (U.S.) Store Listing

### Name (6 / 30 chars)
```text
LEXORA
```

### Subtitle (29 / 30 chars)
```text
Offline Interpreter Knowledge
```

### Promotional Text (156 / 170 chars)
```text
Instant offline lookup for acronyms, polysemy, contextual translations, and on-device PDF term extraction — built for interpreters with zero cloud tracking.
```

### Keywords (93 / 100 chars)
```text
interpreter,glossary,terminology,offline,dictionary,acronyms,translation,pdf,conference,local
```

### Description
```text
The interpreter thinks. The system connects.

LEXORA is a 100% offline, local-first knowledge assistant built for professional interpreters, translators, and multilingual specialists across iPhone, iPad, and Mac.

■ Key Capabilities
• Instant Offline Lookup
  Search acronyms (e.g., ECMP, RDMA), technical terms, and multilingual aliases across English, Korean, Japanese, and Russian with zero network latency.

• Automatic Polysemy Disambiguation
  Distinguish domain-specific meanings at a glance — such as Alignment across AI/ML, Business, and Engineering, or legal distinctions in court interpreting.

• Contextual Translations & Personal Preferences (★)
  Compare register-specific candidates (e.g., patient-friendly vs. clinical terminology) and star your preferred expressions without overwriting verified source entries.

• On-Device PDF Term Extraction
  Import conference slides or briefing PDFs to automatically extract acronyms and domain terms and link them to your local knowledge graph — your confidential documents never leave your device.

• True Local-First Privacy & Portable Backups
  No account, no sign-in, and no cloud server. All data stays in a local SQLite database on your device, with SHA-256 verified portable backups (.lexora-backup.json) you can save directly to iCloud Drive, Google Drive, or Finder.

• Extensible Domain Knowledge Packs
  Includes built-in verified packs for IT/Networking/AI, Medical, and Legal interpreting, plus instant JSON pack import for additional domains.
```

### What's New in Version 1.0.0
```text
Initial release of LEXORA for iPhone, iPad, and Mac:
• Instant offline lookup for acronyms, multilingual aliases, and domain polysemy
• Contextual translation candidates, ★ personal preferences, concept relationships, and provenance badges
• 100% on-device PDF terminology and acronym extraction
• Built-in verified IT/Networking/AI, Medical, and Legal knowledge packs
• SHA-256 verified local backup/restore (iCloud Drive / Google Drive) and external JSON pack import
```

---

## 5. App Privacy & Export Compliance

- **App Privacy (개인정보 보호)**:
  - `Do you or your third-party partners collect data from this app?` → **No, we do not collect data from this app.**
  - 결과 라벨: **Data Not Collected (데이터를 수집하지 않음)**
- **Export Compliance (수출 규정)**:
  - `ITSAppUsesNonExemptEncryption = false`가 이미 `Info.plist`에 반영되어 있습니다.
  - 질문이 표시되면 **No (표준 OS 기능 및 무결성 해시 외 비면제 암호화 미사용)** 선택.

---

## 6. App Review Information (심사 노트)

- **Sign-in required**: 체크 해제 (로그인 없음)
- **Notes**:
```text
LEXORA is a 100% offline, local-first knowledge assistant for professional interpreters.
- No account, sign-in, or internet connection is required.
- Built-in verified Knowledge Packs (IT/Networking/AI, Medical, Legal) load automatically on first launch.
- To test core features in Lookup:
  1) Search "ECMP" to inspect acronym expansion, translation, related concepts, and provenance.
  2) Search "Alignment" to inspect automatic domain polysemy separation (4 senses).
  3) Open any concept and tap the star/preference control to save a personal preferred translation without overwriting verified sources.
- In Documents, tap "+ Import PDF" with any text-layer PDF to verify 100% on-device term extraction.
- In Settings, you can export/restore SHA-256 verified .lexora-backup.json backups via Files/Finder (iCloud Drive or Google Drive) or import external .json Knowledge Packs.
```

---

## 7. 스크린샷 업로드 매핑 (App Store Connect)

모든 이미지는 불투명 RGB PNG로 규격 검증이 완료되어 있습니다.

| App Store Connect 슬롯 | 해상도 | 폴더 경로 |
| --- | --- | --- |
| **iPhone 6.9" / 6.7" Display** | `1290 × 2796` | `docs/app-store/screenshots/iphone/01..05-*.png` |
| **iPad 13" Display** | `2064 × 2752` | `docs/app-store/screenshots/ipad/01..05-*.png` |
| **Mac** | `2560 × 1600` | `docs/app-store/screenshots/macos/01..05-*.png` |
