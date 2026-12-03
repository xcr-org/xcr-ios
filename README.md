<p align="center"><img src="assets/brand/doc-banner.jpg" alt="Credits (XCR) — shield mark over vertical ∀ cryptographic and mathematical streams" width="100%" /></p>

# Credits for iPhone & iPad (`xcr-ios`)

Official iOS wallet for **Credits (`XCR`)**, connecting the shared [`xcr-org/xcr-ui`](https://github.com/xcr-org/xcr-ui) mobile engine and [`xcr-org/xcr-core`](https://github.com/xcr-org/xcr-core) post-quantum SDK to native Apple iOS APIs:

- **UIKit & Metal (`src/ios.rs`)** — `winit` UIKit lifecycle, Metal GPU rendering, `UIView.safeAreaInsets` edge-to-edge layout, `UIPasteboard`, and private `~/Library/Application Support/Credits` storage.
- **Keychain & Face ID / Touch ID (`src/ios_keychain.rs`)** — Hardware-wrapped wallet key + `BiometryCurrentSet` Keychain unlock (`LAContext`) that invalidates automatically if enrolled biometrics change.
- **AVFoundation Camera (`src/ios_camera.rs`)** — Full-range 4:2:0 luma QR stream into `xcr-mobile`'s pure-Rust `rqrr` scanner (`NSCameraUsageDescription` in [`ios/Info.plist`](crates/xcr-ios/ios/Info.plist)).
- **App Store Privacy & Licence Manifests (`ios/PrivacyInfo.xcprivacy`, `assets/licences.txt`)** — Zero tracking, zero server-collected data, `ITSAppUsesNonExemptEncryption = false`, and licence audit verified on every `cargo test` against `aarch64-apple-ios`.

## Ecosystem Repositories

- **Protocol Core & SDK (`0` external deps):** [`xcr-org/xcr-core`](https://github.com/xcr-org/xcr-core)
- **Shared Design System & Mobile Engine:** [`xcr-org/xcr-ui`](https://github.com/xcr-org/xcr-ui)
- **Credits for iPhone & iPad (this repo):** [`xcr-org/xcr-ios`](https://github.com/xcr-org/xcr-ios)
- **Credits for Android:** [`xcr-org/xcr-android`](https://github.com/xcr-org/xcr-android)
- **Credits Desktop:** [`xcr-org/xcr-desktop`](https://github.com/xcr-org/xcr-desktop)
- **Merchant POS & Web Gateway:** [`xcr-org/xcr-gateway`](https://github.com/xcr-org/xcr-gateway)
- **Websites & Brand Kit:** [`xcr-org/xcr-web`](https://github.com/xcr-org/xcr-web)

## Build for iOS (macOS with Xcode)

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
cargo build -p xcr-ios --bin credits-ios --target aarch64-apple-ios --release
```

## Run the iPhone Preview on Desktop (macOS, Windows, Linux)

```powershell
# Launch interactive iPhone preview (try XCR_MOBILE_DEMO=1 or XCR_MOBILE_FAKE_FACE_ID=1)
cargo run -p xcr-ios --bin credits-ios
```

See [`docs/IOS.md`](docs/IOS.md) for bundling (`Info.plist`), Face ID testing, and architecture details.

## Updating `ui-X.Y.Z` & Verifying

`crates/xcr-ios/Cargo.toml` pins [`xcr-org/xcr-ui`](https://github.com/xcr-org/xcr-ui) (`ui-X.Y.Z`). Run **`cargo fetch`** (rather than `cargo update`) when bumping `ui-X.Y.Z` so third-party dependencies in `Cargo.lock` continue matching `crates/xcr-ios/assets/licences.txt` (`tests/licence_notices.rs`), and ship iOS updates independently at any time (**Tier 1 — zero node impact**):

```sh
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## License

Licensed under **Apache-2.0** ([`LICENSE`](LICENSE) and [`LICENSING.md`](LICENSING.md)); brand usage is governed by [`TRADEMARK.md`](TRADEMARK.md).
