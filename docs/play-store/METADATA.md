# LEXORA — Google Play Console 복붙용 메타데이터 (v1.0.0)

Google Play Console 등록 시 그대로 복사해 사용할 수 있는 한국어·영어 문구와 정책 답변표입니다.
모든 글자 수 제한(App Name ≤ 30, Short Description ≤ 80, Full Description ≤ 4000)을 준수합니다.

---

## 1. 기본 정보 & URL

| 항목 | 입력값 |
| --- | --- |
| **App Name** | `LEXORA` |
| **Default Language** | `Korean (ko-KR)` 또는 `English (United States)` |
| **App or Game** | `App` |
| **Category** | `Reference` (참고 자료) 또는 `Productivity` (생산성) |
| **Free or Paid** | `Free` (무료) |
| **Privacy Policy URL** | `https://mj-best.github.io/my-words-note-flutter/privacy.html` |
| **Website / Support URL** | `https://mj-best.github.io/my-words-note-flutter/` |

---

## 2. 한국어 (ko-KR) 스토어 등록정보

### 앱 이름 (6 / 30자)
```text
LEXORA
```

### 간단한 설명 (49 / 80자)
```text
통역사를 위한 100% 오프라인 지식 그래프 · 약어 · 다의어 · PDF 자동 용어 추출 앱
```

### 자세한 설명
```text
통역사는 통역에 집중하세요. 지식의 연결과 정리는 LEXORA가 합니다.

LEXORA는 국제회의, 기술 발표, 의료·법률 통역 현장에서 전문 용어, 약어, 분야별 다의어, 맥락별 번역 후보, 개념 간 관계를 인터넷 없이 즉시 찾아볼 수 있는 로컬 우선(Local-first) 통역사 지식 보조 앱입니다.

■ 주요 기능
• 약어·전문용어 0.01초 오프라인 검색
  ECMP, RDMA 같은 약어부터 한국어·영어·일본어·러시아어 다국어 표현까지 한 번의 검색으로 정의, 번역, 관련 개념을 확인합니다.

• 온톨로지 기반 분야별 다의어 분기 (Sense Fork)
  Alignment(AI 가치 정렬 / 비즈니스 정합성 / 공학 축 맞춤), defendant(형사 피고인 / 민사 피고), 양성(良性 종양 / 陽性 반응)처럼 상황에 따라 달라지는 의미를 도메인별 분기 다이어그램으로 한눈에 구분합니다.

• 미니멀 개념 그래프(Concept Graph) & 온톨로지 탐색
  상위 개념(is a · part of), 의존 관계(depends on), 혼동 주의(≠ contrast) 관계를 깔끔한 인터랙티브 그래프로 탐색합니다.

• 맥락별 번역 후보 & ★ 개인 선호 표현
  환자 설명용 vs 의료진용, 기술 회의 vs 공식 발표 등 상황별 후보를 비교하고 내가 선호하는 표현을 ★로 저장하세요. 개인 선호는 검증된 원본 출처를 덮어쓰지 않고 안전하게 분리 보관됩니다.

• 회의 PDF 100% 오프라인 자동 용어 추출
  회의 자료 PDF나 텍스트를 선택하기만 하면 기기 내부 Rust 엔진이 약어와 핵심 전문 용어를 자동 추출해 기존 지식 그래프에 연결합니다. 문서는 기기 밖으로 전송되지 않습니다.

• 로컬 SQLite 저장 & Google Drive 파일 백업
  회원가입, 로그인, 클라우드 서버가 필요 없습니다. SHA-256 무결성이 검증된 백업 파일(.lexora-backup.json)을 Google Drive나 기기 저장소에 직접 보관·복원할 수 있으며, 외부 도메인 지식 팩(.json)도 앱 업데이트 없이 추가할 수 있습니다.
```

---

## 3. English (en-US) Store Listing

### App Name (6 / 30 chars)
```text
LEXORA
```

### Short Description (78 / 80 chars)
```text
Offline interpreter knowledge graph: acronyms, polysemy & on-device PDF terms.
```

### Full Description
```text
The interpreter thinks. The system connects.

LEXORA is a 100% offline, local-first knowledge graph and ontology assistant designed for professional interpreters, translators, and multilingual specialists.

■ Key Features
• Instant Offline Lookup
  Search acronyms (ECMP, RDMA), technical concepts, and multilingual aliases across English, Korean, Japanese, and Russian with zero network latency.

• Ontology Sense Fork & Polysemy Disambiguation
  Visually separate domain-specific meanings at a glance — Alignment across AI/ML, Business, and Engineering, or criminal vs. civil distinctions in legal interpreting.

• Minimalist Concept Graph (1-Hop / 2-Hop)
  Navigate broader taxonomy (is a / part of), dependencies (depends on), and mistranslation traps (≠ contrast) cleanly without visual clutter.

• Contextual Translations & Personal Preferences (★)
  Compare audience-specific candidates (e.g., patient-friendly vs. clinical terminology) and star your preferred expressions without overwriting verified source entries.

• On-Device PDF Term Extraction
  Import conference slides or briefing PDFs via Android's system file picker to extract acronyms and domain terms completely offline — confidential documents never leave your device.

• True Local-First Privacy & Google Drive File Backup
  No account, no sign-in, no tracking, and zero dangerous permissions. Back up or restore your SHA-256 verified .lexora-backup.json directly to Google Drive or local storage, and import external JSON Knowledge Packs anytime.
```

---

## 4. Google Play 데이터 보안 (Data Safety) 답변표

| 질문 | 선택값 |
| --- | --- |
| Does your app collect or share any of the required user data types? | **No** (수집·공유 없음) |
| App permissions | 위험 권한 없음 (`INTERNET` 포함 네트워크·저장소 권한 일체 미사용, Android SAF만 사용) |
| App access (심사용 로그인) | **All functionality is available without special access** (로그인 불필요) |
| Ads (광고 포함 여부) | **No, my app does not contain ads** |
| Content Rating (콘텐츠 등급) | 전체 연령가 (모두 `No`) |

---

## 5. 그래픽 자산 업로드 매핑 (`docs/play-store/`)

| Google Play Console 항목 | 규격 | 파일 경로 |
| --- | --- | --- |
| **App Icon** | `512 × 512` PNG | `docs/play-store/icon-512.png` |
| **Feature Graphic (필수)** | `1024 × 500` PNG | `docs/play-store/feature-graphic-1024x500.png` |
| **Phone Screenshots** | `1080 × 1920` PNG (9:16) | `docs/play-store/screenshots/phone/01..05-*.png` |
| **Tablet Screenshots** | `1600 × 2560` PNG | `docs/play-store/screenshots/tablet/01..04-*.png` |
