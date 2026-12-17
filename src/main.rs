#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod bar;
mod model;
mod repository;
mod session;
mod shortcuts;
mod ui;
mod win32;

fn main() {
    if let Err(error) = ui::run() {
        let message: Vec<u16> = format!("RDP Dock 启动失败：\n{error}")
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let title = crate::win32::wide("RDP Dock");
        unsafe {
            win32::MessageBoxW(
                0,
                message.as_ptr(),
                title.as_ptr(),
                win32::MB_ICONERROR | win32::MB_OK,
            );
        }
        std::process::exit(1);
    }
}
