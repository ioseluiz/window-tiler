// Sin consola en release: la aplicacion vive en la bandeja, no en una terminal.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    window_tiler::run()
}
