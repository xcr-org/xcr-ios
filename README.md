<p align="center"><img src="assets/brand/doc-banner.jpg" alt="Credits (XCR) — shield mark over vertical ∀ cryptographic and mathematical streams" width="100%" /></p>

# Credits for iPhone and iPad (`xcr-ios`)

`xcr-ios` is the iOS wallet for **Credits (`XCR`)**. The wallet engine and every screen come from the shared [`xcr-org/xcr-ui`](https://github.com/xcr-org/xcr-ui) crates; this repository adds only what is specific to iOS:

- **UIKit and Metal (`src/ios.rs`):** the `winit` UIKit lifecycle, Metal rendering, safe-area insets, the pasteboard, and app-private storage in `Library/Application Support/Credits`.
- **Keychain with Face ID and Touch ID (`src/ios_keychain.rs`):** a device-only key that the wallet file is bound to, and an optional biometric unlock that iOS invalidates when the enrolled biometrics change.
- **Camera (`src/ios_camera.rs`):** AVFoundation frames for the shared QR scanner.
- **App metadata:** [`ios/Info.plist`](crates/xcr-ios/ios/Info.plist), [`ios/PrivacyInfo.xcprivacy`](crates/xcr-ios/ios/PrivacyInfo.xcprivacy) and the open-source notices in `assets/licences.txt`.

**Status: coming soon.** Credits launches with nodes and Credits Desktop for Windows and Linux. Credits for iPhone and iPad is developed here in the open and will be released once it has been fully tested. This repository does not yet produce an App Store or TestFlight build. Its workflow builds, lints and tests the code; bundling and signing are manual steps (see [`docs/IOS.md`](docs/IOS.md)).

## Build

You need Rust 1.88 or later. Building for a device needs macOS with Xcode.

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
cargo build -p xcr-ios --bin credits-ios --target aarch64-apple-ios --release
```

## Run the preview on a desktop

You can run the same screens in an iPhone-sized window on macOS, Windows or Linux:

```sh
cargo run -p xcr-ios --bin credits-ios

# With a populated demo wallet
XCR_MOBILE_DEMO=1 cargo run -p xcr-ios --bin credits-ios
```

[`docs/IOS.md`](docs/IOS.md) lists the other preview settings.

## Develop

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check advisories bans sources
```

`.github/workflows/ci.yml` runs these checks on macOS, Linux and Windows. It also runs Clippy for `aarch64-apple-ios` and `aarch64-apple-ios-sim`, and confirms that no desktop-preview override is compiled into the device library.

- **Dependency pin:** `crates/xcr-ios/Cargo.toml` pins `xcr-ui` and `xcr-mobile` by a `ui-X.Y.Z` tag of [`xcr-org/xcr-ui`](https://github.com/xcr-org/xcr-ui). That tag decides which shared screens and which `xcr-core` version the app has.
- **Licence notices:** `tests/licence_notices.rs` compares `crates/xcr-ios/assets/licences.txt` with the dependency tree for `aarch64-apple-ios` on every test run. When you change the tag, run `cargo fetch`, not `cargo update`, so that third-party crate versions stay as locked. If a dependency does change, regenerate the notices with `XCR_UPDATE_LICENCES=1 cargo test -p xcr-ios --test licence_notices`.
- **Independent updates:** an app update never affects validator consensus and never requires a node upgrade.

## Documentation

- [`docs/IOS.md`](docs/IOS.md): platform integration, bundling, preview settings and remaining work.
- [`docs/MOBILE.md` in `xcr-ui`](https://github.com/xcr-org/xcr-ui/blob/main/docs/MOBILE.md): the shared wallet screens.
- [`docs/DESIGN.md` in `xcr-ui`](https://github.com/xcr-org/xcr-ui/blob/main/docs/DESIGN.md): the design system.

## Related repositories

| Repository | Contents |
| :--- | :--- |
| [`xcr-org/xcr-core`](https://github.com/xcr-org/xcr-core) | Core protocol, node (`xcr-node`), command-line wallet (`xcr-cli`), wallet SDK (`xcr-sdk`) and protocol specifications |
| [`xcr-org/xcr-gateway`](https://github.com/xcr-org/xcr-gateway) | Self-hosted merchant gateway (`xcr-gateway`): checkout and `HTTP 402` payment endpoints, browser wallet, practice-network explorer feed and the EVM atomic-swap contract |
| [`xcr-org/xcr-ui`](https://github.com/xcr-org/xcr-ui) | Shared design system (`xcr-ui`), mobile wallet engine (`xcr-mobile`) and multi-chain wallet library (`xcr-multichain`) |
| [`xcr-org/xcr-desktop`](https://github.com/xcr-org/xcr-desktop) | Credits Desktop (`xcr-desktop`) for Windows and Linux (macOS coming soon), and its signed update manifests |
| [`xcr-org/xcr-ios`](https://github.com/xcr-org/xcr-ios) (this repository) | Credits for iPhone and iPad (`xcr-ios`), coming soon |
| [`xcr-org/xcr-android`](https://github.com/xcr-org/xcr-android) | Credits for Android (`xcr-android`), coming soon |
| [`xcr-org/xcr-web`](https://github.com/xcr-org/xcr-web) | The Credits websites (`xcr-credits.com`, `.org`, `.dev`, `.net`) and brand kit |

## Contributing

Pull requests are welcome; see [CONTRIBUTING.md](CONTRIBUTING.md) and the project's [governance and release process](https://github.com/xcr-org/xcr-core/blob/main/docs/GOVERNANCE.md). Please report security issues privately through [GitHub Security Advisories](https://github.com/xcr-org/xcr-core/security/advisories/new).

## Licence

Licensed under **Apache-2.0**. See [`LICENSE`](LICENSE) and [`LICENSING.md`](LICENSING.md). Use of the brand is governed by [`TRADEMARK.md`](TRADEMARK.md).
