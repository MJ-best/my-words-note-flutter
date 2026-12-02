# LEXORA Android App (Kotlin · Jetpack Compose · Rust Core UniFFI)

Native Material 3 Android client sharing the exact same **Rust Core Engine (`lexora-core` + `lexora-ffi`)** as LEXORA for iOS & macOS.

## Highlights

- **100% Offline SQLite FTS5**: Instant acronym, multilingual alias, and polysemy lookup with zero network permissions.
- **Minimalist Knowledge Graph & Ontology UI**: Interactive Compose `Canvas` Concept Ego-Graph (1-Hop / 2-Hop), Sense Fork diagram for multi-sense queries (`Alignment`, `defendant`, `양성`), and Ontology Graph Explorer in `Library → Graph`.
- **Google Drive & Local Backup via SAF**: Export/restore SHA-256 verified `.lexora-backup.json` backups and import `.pdf` / `.lexora-pack.json` files via Android Storage Access Framework — zero broad storage permissions required.
- **Google Play Store Ready**: `targetSdk = 35`, 64-bit `arm64-v8a` + `armeabi-v7a` + `x86_64`, **16 KB page-size alignment** (NDK r27+ & JNA 5.15.0 AAR), R8 shrinking with UniFFI ProGuard rules, and Adaptive Icons from the official logo.

## Quick Start

```bash
# 1. Local setup (creates upload keystore & android/keystore.properties, builds .so libs)
./scripts/setup-android-local.sh

# 2. Build signed Google Play App Bundle (.aab)
./scripts/build-android-release.sh --skip-rust
```

See [docs/PLAY_STORE_RELEASE.md](../docs/PLAY_STORE_RELEASE.md) and [docs/play-store/METADATA.md](../docs/play-store/METADATA.md).
