#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
#[allow(dead_code)]
mod app;

#[cfg(windows)]
mod artwork;

#[cfg(windows)]
mod preview;

#[cfg(windows)]
mod registry_settings;

#[cfg(windows)]
mod screensaver;

#[cfg(windows)]
mod window;

#[cfg(windows)]
fn main() {
    if std::env::current_exe().ok().and_then(|path| path.extension().map(|ext| ext.to_string_lossy().eq_ignore_ascii_case("scr"))).unwrap_or(false) {
        screensaver::run();
        return;
    }
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new(registry_settings::MACHINE_ARGUMENT)) {
        registry_settings::run_machine_helper();
    }
    window::run();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("此程序需要 Windows 10 或 Windows 11。");
}
