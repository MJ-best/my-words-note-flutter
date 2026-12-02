# LEXORA — Android (Google Play Store) Release Guide

이 문서는 **LEXORA Android (Kotlin + Jetpack Compose + Rust Core UniFFI)** 앱을 로컬에서 서명 빌드(`.aab`)하고 Google Play Console에 배포하기 위한 체크리스트입니다.

> 스토어에 그대로 복사해 넣을 한국어/영어 문구·데이터 보안 답변·그래픽 자산 경로는 [docs/play-store/METADATA.md](play-store/METADATA.md)에 정리되어 있습니다.

---

## 1. 이미 반영된 Google Play 심사 필수 항목

| 항목 | 상태 | 위치 |
| --- | --- | --- |
| **Target SDK 35 (Android 15)** | 완료 | `android/app/build.gradle.kts` (`compileSdk = 35`, `targetSdk = 35`, `minSdk = 26`) |
| **16 KB 메모리 페이지 크기 정렬** | 완료 | `scripts/build-android-libs.sh` (`-Wl,-z,max-page-size=16384` + NDK r27c + `jna:5.15.0@aar` + `useLegacyPackaging = false`) |
| **64비트 네이티브 ABI 지원** | 완료 | `arm64-v8a`, `armeabi-v7a`, `x86_64` (`liblexora_ffi.so`) |
| **R8 코드 축소 & UniFFI/JNA 유지** | 완료 | `android/app/proguard-rules.pro` (`isMinifyEnabled = true`, `isShrinkResources = true`) |
| **위험 권한 0개 (SAF 파일 선택기)** | 완료 | `android/app/src/main/AndroidManifest.xml` (네트워크·저장소 권한 없음, PDF/백업은 시스템 SAF 사용) |
| **Adaptive Icon & 512px 아이콘** | 완료 | `assets/lexora-logo-1024.png` → `android/app/src/main/res/mipmap-*` & `docs/play-store/icon-512.png` |
| **Feature Graphic & 스크린샷** | 완료 | `docs/play-store/feature-graphic-1024x500.png`, `docs/play-store/screenshots/{phone,tablet}/` |
| **개인정보처리방침 URL (배포 완료)** | 완료 | `https://mj-best.github.io/my-words-note-flutter/privacy.html` |

---

## 2. 로컬 초기 설정 & 업로드 키스토어 생성 (최초 1회)

사전 요구사항: **JDK 17+**, **Rust (`rustup`)**, **Android SDK + NDK r27+** (Android Studio → SDK Manager에서 `NDK (Side by side) 27.x` 체크)

```bash
git clone https://github.com/MJ-best/my-words-note-flutter.git
cd my-words-note-flutter

# 1) Rust Android 타겟 설치 + Upload Keystore(.jks) 및 android/keystore.properties 생성 + liblexora_ffi.so 빌드
./scripts/setup-android-local.sh
```

> **주의:** 생성된 `android/lexora-upload.jks`와 `android/keystore.properties`는 `.gitignore`로 커밋되지 않습니다. 안전한 백업 저장소(비밀번호 관리자 등)에 별도로 보관하세요.

---

## 3. 서명된 Google Play App Bundle (`.aab`) 빌드

```bash
# Release .aab 빌드 (R8 난독화/축소 + 16 KB 정렬 + 서명)
./scripts/build-android-release.sh --skip-rust
```

- 산출물 위치: `android/app/build/outputs/bundle/release/app-release.aab`
- 다음 버전을 올릴 때: `./scripts/build-android-release.sh --skip-rust --version-code 2 --version-name 1.0.1`
- 실기기 테스트용 APK도 함께 만들려면 `--apk` 옵션을 추가하세요.

---

## 4. Google Play Console 업로드 및 출시 순서

1. [Google Play Console](https://play.google.com/console) → **Create app** (`LEXORA`, Free, App)
2. **Play App Signing** 활성화 (Google이 앱 서명 키 관리, 로컬 `.jks`는 Upload Key로 동작)
3. **App content (앱 콘텐츠)** 작성:
   - Privacy Policy URL: `https://mj-best.github.io/my-words-note-flutter/privacy.html`
   - Data Safety: **No** (데이터 수집/공유 없음 — [METADATA.md](play-store/METADATA.md) 참고)
   - App access / Ads / Content Rating / Target Audience 작성
4. **Main store listing (기본 스토어 등록정보)**:
   - [METADATA.md](play-store/METADATA.md) 문구 붙여넣기
   - 아이콘(`icon-512.png`), 그래픽 이미지(`feature-graphic-1024x500.png`), 스크린샷(`screenshots/phone/`, `screenshots/tablet/`) 업로드
5. **Testing → Closed testing (또는 Internal testing)** 트랙에 `app-release.aab` 업로드 후 검토 제출
   - *(개인 개발자 신규 계정의 경우 Google 정책상 프로덕션 출시 전 비공개 테스트 12명·14일 요건이 적용됩니다.)*
