#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
#[allow(dead_code)]
mod app;

#[cfg(windows)]
mod artwork;

#[cfg(windows)]
mod preview;

#[cfg(windows)]
mod window;

#[cfg(windows)]
fn main() {
    window::run();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("此程序需要 Windows 10 或 Windows 11。");
}
