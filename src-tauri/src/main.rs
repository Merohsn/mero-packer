// Windows release builds have no console window; a double-click should not
// flash a terminal. Debug builds keep it for logs.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    mero_packer_lib::run();
}
