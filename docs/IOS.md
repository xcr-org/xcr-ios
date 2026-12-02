# Credits for iPhone & iPad (`xcr-ios`)

`xcr-ios` is the native Apple iOS platform layer for **Credits (`XCR`)**. All wallet state, post-quantum cryptography ([`xcr-org/xcr-core`](https://github.com/xcr-org/xcr-core)), and touch-first screens ([`xcr-org/xcr-ui`](https://github.com/xcr-org/xcr-ui)) are shared without duplication; this repository contains strictly the iOS-specific bindings, permissions, App Store licence manifest, and build pipeline.

For the shared mobile wallet features, tabs, send-safety rules, and design system, see [`xcr-org/xcr-ui` `docs/MOBILE.md`](https://github.com/xcr-org/xcr-ui/blob/main/docs/MOBILE.md) and [`DESIGN.md`](https://github.com/xcr-org/xcr-ui/blob/main/docs/DESIGN.md).

## iOS Platform Integration (`crates/xcr-ios`)

- **UIKit & Metal (`src/ios.rs`):** `winit` 0.30 UIKit lifecycle, `wgpu` 24 Metal backend, `UIView.safeAreaInsets` edge-to-edge layout around Dynamic Island / notch / home indicator, `UIPasteboard` clipboard integration, and private `~/Library/Application Support/Credits` storage. Backgrounding drops the GPU surface, pauses network polling, and locks the wallet after 2 minutes.
- **Keychain & Face ID / Touch ID (`src/ios_keychain.rs`):** Wraps the local `XCRENC01` wallet file with a random hardware-bound Keychain secret in addition to the user's passcode. Enabling *Unlock with Face ID* stores an unlock seed with `BiometryCurrentSet` access control (`LAContext`) — if enrolled faces or fingerprints change, iOS invalidates the item automatically and falls back to the passcode. [`crates/xcr-ios/ios/Info.plist`](../crates/xcr-ios/ios/Info.plist) provides `NSFaceIDUsageDescription`.
- **AVFoundation Camera (`src/ios_camera.rs`):** Streams the luma plane of `AVCaptureVideoDataOutput` 4:2:0 buffers into `xcr-mobile`'s pure-Rust `rqrr` QR decoder (`NSCameraUsageDescription` in [`Info.plist`](../crates/xcr-ios/ios/Info.plist)).
- **Phone Mining Sensors (`src/ios_device.rs`):** Reads `UIDevice` charging state and battery level on the main queue, `NSProcessInfo.thermalState` (pausing at `serious` or higher), and network reachability (requiring non-cellular connectivity unless mobile data is explicitly enabled). Because iOS suspends backgrounded apps and does not expose raw battery temperature to apps, while-charging earn-only mining runs while Credits is foregrounded and relies on `NSProcessInfo.thermalState` for heat safety.
- **App Store Licence Audit (`assets/licences.txt`):** Verified on every `cargo test` against `aarch64-apple-ios` via `xcr_mobile::licences::audit`, ensuring zero Android-only crates appear in the iOS bundle.

## Building for iPhone & iPad (macOS with Xcode)

Apple code signing requires macOS with Xcode installed:

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
cargo build -p xcr-ios --bin credits-ios --target aarch64-apple-ios --release
```

`credits-ios` is the UIKit executable (`winit` starts UIKit from `main`). Bundle it into an `.app` alongside [`crates/xcr-ios/ios/Info.plist`](../crates/xcr-ios/ios/Info.plist) using `cargo-bundle`, `xbuild` (`x build --platform ios`), or an Xcode wrapper linking `libxcr_ios.a`, then sign with your Apple Developer Team ID.

## Running the iPhone Preview on Desktop

You can run and test the iOS wallet UI in an iPhone-sized desktop window on macOS, Windows, or Linux (using an isolated `ios-preview` data directory separate from Credits Desktop):

```powershell
cargo run -p xcr-ios --bin credits-ios
```

Useful environment variables for preview testing:
- `XCR_MOBILE_DEMO=1` — Opens a populated offline demo wallet with tokens, pools, orders, and activity.
- `XCR_MOBILE_FAKE_FACE_ID=1` (with a temporary `XCR_MOBILE_DATA_DIR`) — Enables an in-memory Face ID store to exercise Face ID enrollment and unlock flows on desktop.
- `XCR_MOBILE_FAKE_CAMERA=<text>` — Feeds a synthetic QR code of `<text>` into the scanner.
- `XCR_MOBILE_DEVICE="battery=60"` or `"charging=0"` — Simulates battery/charging states for phone mining.
- `XCR_MOBILE_TEXT_SCALE=1.5` / `XCR_MOBILE_REDUCE_MOTION=1` — Tests Dynamic Type scaling and reduced motion.

## Remaining Device Polish

- **Dynamic Type, Reduce Motion & Haptics on device:** Wire `UIApplication.preferredContentSizeCategory`, `UIAccessibility.isReduceMotionEnabled`, and `UIImpactFeedbackGenerator` / `UINotificationFeedbackGenerator` via `objc2` on the main thread.
- **Local time zone & biometric send confirmation:** Display activity timestamps in the device's local time zone and optional Face ID confirmation on high-value sends.
- **App Store packaging:** App icon asset catalog, launch screen, and App Store Connect signing profile.
