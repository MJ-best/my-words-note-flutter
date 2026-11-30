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
# 1. Configure your Apple Developer Team (gitignored)
cp apple/Config/Local.xcconfig.example apple/Config/Local.xcconfig

# 2. Build multiplatform LexoraCore.xcframework + Swift UniFFI bindings + Lexora.xcodeproj
./scripts/build-apple-xcframework.sh

# 3. Open in Xcode and run Lexora-iOS or Lexora-macOS
open apple/Lexora.xcodeproj
```

See [docs/APP_STORE_RELEASE.md](../docs/APP_STORE_RELEASE.md) for the complete TestFlight and App Store Connect submission checklist.
