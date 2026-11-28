#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release
mod gui;


fn main() {
    let _ = gui::main_gui();
}
