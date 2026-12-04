<p align="center"><img src="../assets/brand/doc-banner.jpg" alt="Credits (XCR) — shield mark over vertical ∀ cryptographic and mathematical streams" width="100%" /></p>

# Credits for iPhone and iPad: platform guide

`xcr-ios` is the iOS platform layer for **Credits (`XCR`)**. Wallet state, cryptography ([`xcr-org/xcr-core`](https://github.com/xcr-org/xcr-core)) and the touch screens ([`xcr-org/xcr-ui`](https://github.com/xcr-org/xcr-ui)) are shared. This repository contains only the iOS bindings, the app metadata, the licence notices and the build checks.

For the wallet's screens and the design system, see [`docs/MOBILE.md`](https://github.com/xcr-org/xcr-ui/blob/main/docs/MOBILE.md) and [`docs/DESIGN.md`](https://github.com/xcr-org/xcr-ui/blob/main/docs/DESIGN.md) in `xcr-ui`. Those documents describe `xcr-ui` on `main`; this app has the screens of the `ui-X.Y.Z` tag pinned in [`crates/xcr-ios/Cargo.toml`](../crates/xcr-ios/Cargo.toml).

## Platform integration (`crates/xcr-ios`)

- **UIKit and Metal (`src/ios.rs`):** the `winit` UIKit lifecycle and the `wgpu` Metal backend. Layout follows `UIView.safeAreaInsets` around the Dynamic Island, notch and home indicator. Data is stored in the app's private `Library/Application Support/Credits` folder. Everything the app copies to `UIPasteboard` stays on this device (it is kept out of Universal Clipboard) and expires after 60 seconds. The recovery phrase is never copied: it is shown only to be written down. The app reads the pasteboard only when you press a Paste button. When the app goes to the background, it drops the GPU surface and pauses network polling, and the wallet locks after 2 minutes away.
- **Keychain with Face ID and Touch ID (`src/ios_keychain.rs`):** the wallet file (`XCRENC01`) is encrypted with the passcode and with a random device key that is stored in the Keychain as a device-only item, so a copy of the file cannot be opened elsewhere. When you turn on biometric unlock, the app stores an unlock copy of the seed under `BiometryCurrentSet` access control. iOS shows the Face ID or Touch ID prompt itself, and deletes the item if the enrolled faces or fingerprints change or the device passcode is removed; the wallet passcode is then needed again. [`Info.plist`](../crates/xcr-ios/ios/Info.plist) provides `NSFaceIDUsageDescription`.
- **Camera (`src/ios_camera.rs`):** asks `AVCaptureVideoDataOutput` for full-range 4:2:0 frames (`'420f'`) and passes the brightness plane to the QR decoder in `xcr-mobile` (`rqrr`). `Info.plist` provides `NSCameraUsageDescription`.
- **Privacy manifest and export compliance:** [`ios/PrivacyInfo.xcprivacy`](../crates/xcr-ios/ios/PrivacyInfo.xcprivacy) declares no tracking (`NSPrivacyTracking` is `false`), no collected data types, and the required-reason APIs the app uses (file timestamps, `C617.1`; system boot time, `35F9.1`). `Info.plist` sets `ITSAppUsesNonExemptEncryption` to `false`.
- **Licence notices (`assets/licences.txt`):** checked against the `aarch64-apple-ios` dependency tree on every `cargo test`, through `xcr_mobile::licences::audit`.

`unsafe` code is denied across the crate and allowed only in marked blocks at the iOS boundary (pasteboard, Keychain, LocalAuthentication and camera).

## Build for iPhone and iPad

Building for a device needs macOS with Xcode.

1. Add the Rust targets:

   ```sh
   rustup target add aarch64-apple-ios aarch64-apple-ios-sim
   ```

2. Build the executable:

   ```sh
   cargo build -p xcr-ios --bin credits-ios --target aarch64-apple-ios --release
   ```

   `credits-ios` is the UIKit executable; `winit` starts UIKit from `main`. The crate also builds a static library, `libxcr_ios.a`.

3. Bundle the executable into an `.app` with [`crates/xcr-ios/ios/Info.plist`](../crates/xcr-ios/ios/Info.plist) and `PrivacyInfo.xcprivacy`. You can use `cargo-bundle`, `xbuild` (`x build --platform ios`) or an Xcode target that links `libxcr_ios.a`.

4. Sign the bundle with your Apple Developer team.

Steps 3 and 4 are not automated in this repository, and no workflow uploads a build to TestFlight or the App Store.

## Run the preview on a desktop

You can run the wallet in an iPhone-sized window on macOS, Windows or Linux. The preview keeps its data in its own `ios-preview` folder, separate from Credits Desktop.

```sh
cargo run -p xcr-ios --bin credits-ios
```

Environment variables for the preview:

| Variable | Effect |
|---|---|
| `XCR_MOBILE_DEMO=1` | Opens a populated offline demo wallet with tokens, pools, orders and activity. |
| `XCR_MOBILE_FAKE_FACE_ID=1` | Uses an in-memory secure store that reports Face ID, so you can try enrolment and unlock. |
| `XCR_MOBILE_DATA_DIR=<path>` | Keeps the preview's data in `<path>`. Use a temporary folder with the setting above. |
| `XCR_MOBILE_FAKE_CAMERA=<text>` | Shows the scanner a QR code of `<text>`. |
| `XCR_MOBILE_TEXT_SCALE=1.5` | Scales text, to test larger text sizes. |
| `XCR_MOBILE_REDUCE_MOTION=1` | Turns animations off. |

These settings exist only in the desktop preview. `xcr-mobile` refuses to compile the preview for iOS, and CI searches the device library to confirm that none of them is present.

## Remaining work

- **Text size, Reduce Motion and haptics on a device:** read `UIApplication.preferredContentSizeCategory` and `UIAccessibility.isReduceMotionEnabled`, and play haptics with `UIImpactFeedbackGenerator` and `UINotificationFeedbackGenerator`. The shared screens already accept a text scale and a reduce-motion setting and raise haptic events; the iOS layer does not supply or play them yet.
- **Local time zone and biometric confirmation of sends:** show activity times in the device's time zone, and offer Face ID confirmation for large payments.
- **App Store packaging:** an app icon asset catalogue, a launch screen and an App Store Connect signing profile.
- **Bundle build number:** `Info.plist` carries its own `CFBundleVersion`, which is set by hand. `CFBundleShortVersionString` is also set by hand, but must equal the workspace version in `Cargo.toml`: the `bundle_version` test fails when they differ, so update both when you bump the version.
