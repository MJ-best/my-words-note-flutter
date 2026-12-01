# LEXORA Apple App (iOS · iPadOS · macOS)

Native multiplatform SwiftUI client sharing a single **Rust Core Engine (`LexoraCore.xcframework`)** via UniFFI, prepared for both the **iOS App Store** and **Mac App Store**.

## Highlights

- **iPhone & iPad**: Lookup-first `TabView` with compact PRD §8.2 concept cards and native Files integration (iCloud Drive & Google Drive backup/restore).
- **macOS**: Native `NavigationSplitView` sidebar, Menu Bar keyboard shortcuts (`⌘K` Focus Search, `⌘I` Import PDF, `⌘⇧P` Import Knowledge Pack, `⌘⇧B` Export Backup), App Sandbox compliant (`files.user-selected.read-write`, zero network permissions required).
- **External Domain Collector Ready**: Import `.lexora-pack.json` files produced by external word collectors directly in `Settings → Import External Domain Knowledge Pack` (see [docs/KNOWLEDGE_PACK_SPEC.md](../docs/KNOWLEDGE_PACK_SPEC.md)).
- **App Store Compliance Built In**:
  - `LexoraApp/Resources/PrivacyInfo.xcprivacy` (Apple Privacy Manifest — zero tracking / zero data collection)
  - `LexoraApp/Resources/Assets.xcassets/AppIcon.appiconset/` (opaque PNG icons for iOS 1024px + all macOS sizes)
  - `Entitlements/Lexora-macOS.entitlements` (Mac App Store App Sandbox)
  - `ITSAppUsesNonExemptEncryption = false` and `LSApplicationCategoryType = public.app-category.reference`

## Quick Start on macOS

```bash
# 1. One-shot setup: installs Apple Rust targets, XcodeGen, apple/Config/Local.xcconfig,
#    builds LexoraCore.xcframework + Swift bindings, and generates apple/Lexora.xcodeproj
./scripts/setup-macos-local.sh

# 2. Open in Xcode to run on simulator/device
open apple/Lexora.xcodeproj

# 3. Archive for App Store Connect / TestFlight (opens Xcode Organizer)
./scripts/archive-and-upload.sh --platform all --archive-only --open-organizer --skip-rust
```

See [docs/APP_STORE_RELEASE.md](../docs/APP_STORE_RELEASE.md) and [docs/app-store/METADATA.md](../docs/app-store/METADATA.md) for the complete TestFlight and App Store Connect submission checklist.

