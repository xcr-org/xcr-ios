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

//! `Info.plist` carries the app version that iOS and the App Store show. It must equal the
//! Cargo workspace version, so a release bump of `Cargo.toml` cannot ship a stale bundle version.

use std::fs;
use std::path::PathBuf;

fn workspace_version(cargo_toml: &str) -> String {
    let mut in_package = false;
    for line in cargo_toml.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_package = line == "[workspace.package]";
            continue;
        }
        if in_package
            && let Some(rest) = line.strip_prefix("version")
            && let Some(value) = rest.trim_start().strip_prefix('=')
        {
            return value.trim().trim_matches('"').to_string();
        }
    }
    panic!("no version in [workspace.package] of the workspace Cargo.toml");
}

fn plist_string(plist: &str, key: &str) -> String {
    let key_tag = format!("<key>{key}</key>");
    let after_key = plist
        .split_once(&key_tag)
        .unwrap_or_else(|| panic!("Info.plist has no {key}"))
        .1;
    let value = after_key
        .trim_start()
        .strip_prefix("<string>")
        .unwrap_or_else(|| panic!("{key} in Info.plist is not followed by a <string>"));
    value
        .split_once("</string>")
        .unwrap_or_else(|| panic!("unterminated <string> for {key} in Info.plist"))
        .0
        .trim()
        .to_string()
}

#[test]
fn info_plist_short_version_matches_workspace_version() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let cargo_toml = fs::read_to_string(manifest_dir.join("../../Cargo.toml"))
        .expect("read the workspace Cargo.toml");
    let plist = fs::read_to_string(manifest_dir.join("ios/Info.plist")).expect("read Info.plist");

    let workspace = workspace_version(&cargo_toml);
    let bundle = plist_string(&plist, "CFBundleShortVersionString");
    assert_eq!(
        bundle, workspace,
        "ios/Info.plist CFBundleShortVersionString ({bundle}) differs from the workspace version \
         in Cargo.toml ({workspace}); set it to {workspace}"
    );
    // The crate inherits the workspace version, so this is the same check from the package side.
    assert_eq!(workspace, env!("CARGO_PKG_VERSION"));
}
