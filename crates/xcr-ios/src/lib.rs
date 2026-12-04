// ============================================================================================== //
//                          ..::-----::..                                                         //
//                    ..::--=============--::..                     CREDITS (XCR)                 //
//              ..::--=========================--::..               ----------------------------- //
//        ..::--=====================================--::..         PEOPLE * PROGRESS * SECURITY  //
//  ..::--==================-------------==================--::..                                 //
// :==================-------------------------==================:  INTEGRITY                     //
// :==============---------------------------------==============:  INNOVATION                    //
// :==========-----------------------------------------==========:  OPPORTUNITY FOR ALL           //
// :=========--------###---------------------###--------=========:                                //
// :=========-------#####-------------------#####-------=========:  SPDX-License-Identifier:      //
// :=========--------#####-----------------#####--------=========:  Apache-2.0                    //
// :=================#####=================#####=================:  Copyright (c) 2026 Credits    //
// :---------======###############################======---------:                                //
// :---------======###############################======---------:  ----------------------------- //
// :---------=======+++++#####+++++++++#####+++++=======---------:  nllv jpap lqxn dwdn uhlr xbci //
// :---------=============#####=======#####=============---------:  rbcv sxal cupc inxn zczz wjjy //
//  :---------========#########################========---------:   zlpn jdzq tmkj ggpe rxjt bwoe //
//  :---------=========#######################=========---------:   lnlk qsyw sbyw jrpd verh sjhs //
//  :----------=============######+######=============----------:   xgdo xgfu                     //
//   :----------=============###########=============----------:    ----------------------------- //
//    :----------=============#########=============----------:                                   //
//     :-----------============#######============-----------:       VALORES * CONNEXIO * AUCTIO  //
//      :-----------============#####============-----------:                                     //
//        :-----------===========###===========-----------:                                       //
//         :------------==========#==========------------:                                        //
//           :-------------===============-------------:                                          //
//             ::---------------=====---------------::                                            //
//                ::-------------------------------::                                             //
//                   ::-------------------------::                                                //
//                       :::---------------:::                                                    //
//                            :::::::::::                                                         //
// ============================================================================================== //

//! **Credits for iPhone & iPad (`xcr-ios`).**
//!
//! Connects the shared [`xcr_mobile`] wallet engine and [`xcr_ui`] design system to Apple's iOS
//! platform APIs:
//!
//! - **UIKit & Metal (`ios.rs`):** `winit` UIKit lifecycle, `Backends::METAL`, sandboxed
//!   `~/Library/Application Support/Credits` storage, `UIView.safeAreaInsets`, and `UIPasteboard`.
//! - **Keychain & Face ID / Touch ID (`ios_keychain.rs`):** hardware-bound device key +
//!   `BiometryCurrentSet` Keychain item (`LAContext`).
//! - **AVFoundation QR Scanner (`ios_camera.rs`):** 4:2:0 luma frames streamed into `xcr-mobile`'s
//!   pure-Rust `rqrr` scanner.

#[cfg(target_os = "ios")]
mod ios;
#[cfg(target_os = "ios")]
mod ios_camera;
#[cfg(target_os = "ios")]
mod ios_keychain;
// Pure, safe frame copying: built for iOS, and for tests on any computer.
#[cfg(any(target_os = "ios", test))]
mod luma;

/// Canonical GitHub repository for Credits for iOS.
pub const SOURCE_URL: &str = "https://github.com/xcr-org/xcr-ios";

/// Open-source licence notices for the exact third-party crates compiled into the iOS build.
pub const IOS_LICENCES_TXT: &str = include_str!("../assets/licences.txt");

/// Registers iOS-specific open-source notices and starts either the UIKit app (on iOS) or the
/// iPhone-sized desktop preview window (on macOS, Windows, and Linux).
pub fn start() {
    xcr_mobile::licences::install_platform_notices(SOURCE_URL, IOS_LICENCES_TXT);
    #[cfg(target_os = "ios")]
    ios::start();
    #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
    xcr_mobile::preview::run_desktop_preview(
        "Credits for iPhone (preview)",
        "ios-preview",
        xcr_mobile::core::Biometric::FaceId,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ios_notices_exclude_android_crates() {
        let parsed = xcr_mobile::licences::parse(IOS_LICENCES_TXT).expect("valid licences.txt");
        assert!(parsed.components.len() > 40);
        assert!(
            !parsed
                .components
                .iter()
                .any(|c| c.name == "jni" || c.name == "ndk")
        );
    }
}
