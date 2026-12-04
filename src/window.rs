use std::{ffi::OsString, os::windows::ffi::OsStringExt, path::Path, ptr::null};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, WPARAM},
    Graphics::Gdi::{GetStockObject, COLOR_BTNFACE, DEFAULT_GUI_FONT},
    System::LibraryLoader::GetModuleHandleW,
    UI::{
        Controls::Dialogs::{CommDlgExtendedError, GetOpenFileNameW, OPENFILENAMEW, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR, OFN_PATHMUSTEXIST},
        WindowsAndMessaging::*,
    },
};

const IMAGE: i32 = 100;
const PICK: i32 = 101;
const BACKGROUND: i32 = 102;
const LOGO: i32 = 109;
const PICK_LOGO: i32 = 110;
const CLEAR_LOGO: i32 = 111;
const PREVIEW: i32 = 112;

pub(crate) fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

pub(crate) fn notice(hwnd: HWND, text: &str, flags: u32) {
    unsafe { MessageBoxW(hwnd, wide(text).as_ptr(), wide("MyLockScreen").as_ptr(), flags) };
}

pub fn run() {
    unsafe {
        let instance = GetModuleHandleW(null());
        let class_name = wide("RustLockscreenSettings");
        let class = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: instance,
            hCursor: LoadCursorW(0, IDC_ARROW),
            hbrBackground: (COLOR_BTNFACE + 1) as isize,
            lpszClassName: class_name.as_ptr(),
            ..std::mem::zeroed()
        };
        if RegisterClassW(&class) == 0 || !crate::preview::register() {
            notice(0, "无法注册应用窗口。", MB_ICONERROR);
            return;
        }
        let hwnd = CreateWindowExW(
            0, class_name.as_ptr(), wide("MyLockScreen").as_ptr(),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
            CW_USEDEFAULT, CW_USEDEFAULT, 464, 248, 0, 0, instance, null(),
        );
        if hwnd == 0 {
            notice(0, "无法创建应用窗口。", MB_ICONERROR);
            return;
        }
        ShowWindow(hwnd, SW_SHOW);
        let mut message: MSG = std::mem::zeroed();
        while GetMessageW(&mut message, 0, 0, 0) > 0 {
            if IsDialogMessageW(hwnd, &message) == 0 {
                TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    }
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_CREATE => if create_controls(hwnd) { 0 } else { -1 },
        WM_COMMAND if wparam >> 16 == 0 => {
            handle_command(hwnd, (wparam & 0xffff) as i32);
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn create_controls(hwnd: HWND) -> bool {
    let controls = [
        ("STATIC", "锁屏背景", 0, 0, [24, 22, 160, 22]),
        ("EDIT", "", IMAGE, WS_BORDER | WS_TABSTOP | ES_AUTOHSCROLL as u32, [24, 49, 332, 27]),
        ("BUTTON", "浏览…", PICK, WS_TABSTOP, [368, 48, 66, 29]),
        ("STATIC", "LOGO 图片（选填）", 0, 0, [24, 89, 200, 22]),
        ("EDIT", "", LOGO, WS_BORDER | WS_TABSTOP | ES_AUTOHSCROLL as u32, [24, 116, 332, 27]),
        ("BUTTON", "浏览…", PICK_LOGO, WS_TABSTOP, [368, 115, 66, 29]),
        ("BUTTON", "清空 LOGO", CLEAR_LOGO, WS_TABSTOP, [24, 159, 128, 29]),
        ("BUTTON", "预览", PREVIEW, WS_TABSTOP, [165, 159, 128, 29]),
        ("BUTTON", "应用锁屏", BACKGROUND, WS_TABSTOP, [306, 159, 128, 29]),
    ];
    let font = GetStockObject(DEFAULT_GUI_FONT);
    let instance = GetModuleHandleW(null());
    for (class, text, id, style, [left, top, width, height]) in controls {
        let control = CreateWindowExW(
            0, wide(class).as_ptr(), wide(text).as_ptr(), WS_CHILD | WS_VISIBLE | style,
            left, top, width, height, hwnd, id as isize, instance, null(),
        );
        if control == 0 {
            return false;
        }
        SendMessageW(control, WM_SETFONT, font as usize, 1);
    }
    true
}

unsafe fn field(hwnd: HWND, id: i32) -> OsString {
    let control = GetDlgItem(hwnd, id);
    let length = GetWindowTextLengthW(control);
    let mut buffer = vec![0; length as usize + 1];
    let copied = GetWindowTextW(control, buffer.as_mut_ptr(), length + 1);
    OsString::from_wide(&buffer[..copied as usize])
}

unsafe fn pick_image(hwnd: HWND, field_id: i32) {
    let mut path = vec![0; 32768];
    let filter = wide("图片文件\0*.jpg;*.jpeg;*.png;*.bmp\0所有文件\0*.*\0");
    let dialog = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: hwnd,
        lpstrFilter: filter.as_ptr(),
        nFilterIndex: 1,
        lpstrFile: path.as_mut_ptr(),
        nMaxFile: path.len() as u32,
        Flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
        ..std::mem::zeroed()
    };
    let mut dialog = dialog;
    if GetOpenFileNameW(&mut dialog) != 0 {
        SetWindowTextW(GetDlgItem(hwnd, field_id), path.as_ptr());
    } else {
        let code = CommDlgExtendedError();
        if code != 0 {
            notice(hwnd, &format!("无法打开文件选择器（{code}）。"), MB_ICONERROR);
        }
    }
}

unsafe fn handle_command(hwnd: HWND, id: i32) {
    let (result, success) = match id {
        PICK => return pick_image(hwnd, IMAGE),
        PICK_LOGO => return pick_image(hwnd, LOGO),
        CLEAR_LOGO => {
            SetWindowTextW(GetDlgItem(hwnd, LOGO), wide("").as_ptr());
            return;
        }
        BACKGROUND | PREVIEW => {
            let path = field(hwnd, IMAGE);
            if path.is_empty() {
                notice(hwnd, "请先选择锁屏图片。", MB_ICONERROR);
                return;
            }
            let logo = field(hwnd, LOGO);
            let logo = (!logo.is_empty()).then(|| std::path::PathBuf::from(logo));
            if id == PREVIEW {
                let result = crate::artwork::compose(Path::new(&path), logo.as_deref())
                    .and_then(|image| crate::preview::show(hwnd, image));
                if let Err(error) = result {
                    notice(hwnd, &format!("无法预览：{error}"), MB_ICONERROR);
                }
                return;
            }
            let result = std::thread::Builder::new()
                .spawn(move || {
                    crate::artwork::apply_background(Path::new(&path), logo.as_deref())
                        .map_err(|error| error.to_string())
                })
                .map_err(|error| error.to_string())
                .and_then(|worker| {
                    worker.join().map_err(|_| "应用锁屏图片时线程意外退出。".to_owned())?
                });
            let result = result.and_then(|()| {
                use std::ffi::OsStr;
                let failures: Vec<_> = [
                    crate::app::set_screensaver_timeout(15),
                    crate::app::set_screensaver_secure(),
                    crate::app::set_display(OsStr::new("ac"), OsStr::new("60")),
                    crate::app::set_locked_display_timeout_ac(),
                ]
                .into_iter()
                .filter_map(|result| result.err().map(|error| error.to_string()))
                .collect();
                if failures.is_empty() {
                    Ok(())
                } else {
                    Err(format!("锁屏图片已应用。以下设置未能完成：\n{}", failures.join("\n")))
                }
            });
            (result, "锁屏图片已应用。屏保等待 15 分钟，恢复时显示登录屏幕。接通电源时，普通关屏和锁定后关屏超时均为 60 分钟。")
        }
        _ => return,
    };
    match result {
        Ok(()) => notice(hwnd, success, MB_ICONINFORMATION),
        Err(error) => notice(hwnd, &format!("操作失败：{error}"), MB_ICONERROR),
    }
}
