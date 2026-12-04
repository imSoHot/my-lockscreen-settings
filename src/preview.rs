use image::RgbaImage;
use std::ptr::null;
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM},
    Graphics::Gdi::{
        BeginPaint, EndPaint, GetStockObject, InvalidateRect, SetStretchBltMode, StretchDIBits,
        BITMAPINFO, BI_RGB, BLACK_BRUSH, COLORONCOLOR, DIB_RGB_COLORS, PAINTSTRUCT, SRCCOPY,
    },
    System::LibraryLoader::GetModuleHandleW,
    UI::WindowsAndMessaging::*,
};

pub unsafe fn register() -> bool {
    let name = crate::window::wide("RustLockscreenPreview");
    RegisterClassW(&WNDCLASSW {
        style: CS_HREDRAW | CS_VREDRAW,
        lpfnWndProc: Some(window_proc),
        hInstance: GetModuleHandleW(null()),
        hCursor: LoadCursorW(0, IDC_ARROW),
        hbrBackground: GetStockObject(BLACK_BRUSH),
        lpszClassName: name.as_ptr(),
        ..std::mem::zeroed()
    }) != 0
}

pub unsafe fn show(owner: HWND, image: RgbaImage) -> crate::artwork::Result<()> {
    show_image(owner, image, false)?;
    Ok(())
}

pub unsafe fn show_image(owner: HWND, mut image: RgbaImage, fullscreen: bool) -> crate::artwork::Result<HWND> {
    for pixel in image.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    let (extended, style, left, top, width, height) = if fullscreen {
        (WS_EX_TOPMOST, WS_POPUP, 0, 0, GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN))
    } else {
        (0, WS_OVERLAPPEDWINDOW, CW_USEDEFAULT, CW_USEDEFAULT, 900, 620)
    };
    let hwnd = CreateWindowExW(
        extended, crate::window::wide("RustLockscreenPreview").as_ptr(),
        crate::window::wide(if fullscreen { "锁屏图片屏保" } else { "锁屏图片预览" }).as_ptr(), style,
        left, top, width, height, owner, 0, GetModuleHandleW(null()), null(),
    );
    if hwnd == 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(Box::new(image)) as isize);
    ShowWindow(hwnd, SW_SHOW);
    InvalidateRect(hwnd, null(), 1);
    Ok(hwnd)
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let image = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut RgbaImage;
    match msg {
        WM_PAINT => {
            let mut paint: PAINTSTRUCT = std::mem::zeroed();
            let dc = BeginPaint(hwnd, &mut paint);
            if let Some(image) = image.as_ref() {
                let mut area: RECT = std::mem::zeroed();
                GetClientRect(hwnd, &mut area);
                let scale = (f64::from(area.right) / f64::from(image.width()))
                    .min(f64::from(area.bottom) / f64::from(image.height()));
                let width = (f64::from(image.width()) * scale).round() as i32;
                let height = (f64::from(image.height()) * scale).round() as i32;
                let mut info: BITMAPINFO = std::mem::zeroed();
                info.bmiHeader.biSize = std::mem::size_of_val(&info.bmiHeader) as u32;
                info.bmiHeader.biWidth = image.width() as i32;
                info.bmiHeader.biHeight = -(image.height() as i32);
                info.bmiHeader.biPlanes = 1;
                info.bmiHeader.biBitCount = 32;
                info.bmiHeader.biCompression = BI_RGB as u32;
                SetStretchBltMode(dc, COLORONCOLOR);
                StretchDIBits(
                    dc, (area.right - width) / 2, (area.bottom - height) / 2, width, height,
                    0, 0, image.width() as i32, image.height() as i32,
                    image.as_raw().as_ptr().cast(), &info, DIB_RGB_COLORS, SRCCOPY,
                );
            }
            EndPaint(hwnd, &paint);
            0
        }
        WM_NCDESTROY => {
            if !image.is_null() {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                drop(Box::from_raw(image));
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
