//! iOS app executable, and an iPhone-sized preview window on macOS, Windows, and Linux.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

fn main() {
    xcr_ios::start();
}
