#![recursion_limit = "256"]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod core;

fn main() {
    // boot
    // yes
    core::cheat::start();
}
