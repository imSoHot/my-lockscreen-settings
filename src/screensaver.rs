use std::{env, fs, path::{Path, PathBuf}};
use windows_sys::Win32::{
    Foundation::POINT,
    UI::WindowsAndMessaging::*,
};

pub fn apply(owner: isize, background: &Path, logo: Option<&Path>) -> crate::artwork::Result<()> {
    let image = crate::artwork::compose(background, logo)?;
    let base = env::var_os("LOCALAPPDATA").ok_or("找不到当前用户的本地应用数据目录。")?;
    let folder = PathBuf::from(base).join("LockscreenSettings");
    fs::create_dir_all(&folder)?;
    let install = tempfile::Builder::new().prefix("image-").tempdir_in(folder)?;
    let image_path = install.path().join("lockscreen.png");
    let saver_path = install.path().join("LockscreenImage.scr");
    image.save(&image_path)?;
    fs::copy(env::current_exe()?, &saver_path)?;
    crate::registry_settings::apply_machine_elevated(owner)?;
    std::thread::Builder::new()
        .spawn(move || crate::app::set_background(&image_path).map_err(|error| error.to_string()))?
        .join().map_err(|_| "应用锁屏图片时线程意外退出。")??;
    let installed_folder = install.into_path();
    crate::registry_settings::apply_user(&installed_folder.join("LockscreenImage.scr"))
        .map_err(|error| format!("锁屏图片已应用，屏保设置写入失败：{error}").into())
}

pub fn run() {
    let argument = env::args().nth(1).unwrap_or_default().to_ascii_lowercase();
    if argument.starts_with("/c") {
        crate::window::notice(0, "屏保使用最近应用的锁屏图片。", MB_ICONINFORMATION);
        return;
    }
    if !argument.is_empty() && argument != "/s" {
        return;
    }
    let Ok(executable) = env::current_exe() else { return };
    let Ok(image) = image::open(executable.with_file_name("lockscreen.png")) else { return };
    unsafe {
        if !crate::preview::register() {
            return;
        }
        let Ok(hwnd) = crate::preview::show_image(0, image.into_rgba8(), true) else { return };
        ShowCursor(0);
        let mut origin = POINT { x: 0, y: 0 };
        GetCursorPos(&mut origin);
        let mut message: MSG = std::mem::zeroed();
        while IsWindow(hwnd) != 0 && GetMessageW(&mut message, hwnd, 0, 0) > 0 {
            match message.message {
                WM_KEYDOWN | WM_SYSKEYDOWN | WM_LBUTTONDOWN | WM_RBUTTONDOWN
                | WM_MBUTTONDOWN | WM_XBUTTONDOWN | WM_MOUSEWHEEL => break,
                WM_MOUSEMOVE => {
                    let mut position = origin;
                    GetCursorPos(&mut position);
                    if position.x.abs_diff(origin.x) > 4 || position.y.abs_diff(origin.y) > 4 {
                        break;
                    }
                }
                _ => {}
            }
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
        if IsWindow(hwnd) != 0 {
            DestroyWindow(hwnd);
        }
        ShowCursor(1);
    }
}
