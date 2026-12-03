// SPDX-License-Identifier: Apache-2.0

use std::path::PathBuf;

#[test]
fn bundled_notices_match_ios_build() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    xcr_mobile::licences::audit::verify_or_update_notices(
        &manifest_dir.join("../.."),
        "xcr-ios",
        &["aarch64-apple-ios"],
        &manifest_dir.join("assets/licences.txt"),
        "Credits for iPhone & iPad (iOS)",
    );
}
