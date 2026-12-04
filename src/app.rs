use std::{
    env,
    error::Error,
    os::windows::ffi::OsStrExt,
    path::Path,
};
use windows::{
    core::{HSTRING, Interface},
    Storage::{IStorageFile, StorageFile},
    System::UserProfile::{LockScreen, UserProfilePersonalizationSettings},
    Win32::System::WinRT::{RoInitialize, RoUninitialize, RO_INIT_MULTITHREADED},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const HELP: &str = "用法
  lockscreen-settings background <图片路径>
  lockscreen-settings --help";

pub fn run() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    match args.as_slice() {
        [] => println!("{HELP}"),
        [command] if command == "--help" || command == "-h" => println!("{HELP}"),
        [command, path] if command == "background" => set_background(Path::new(path))?,
        _ => return Err(format!("参数无效。\n{HELP}").into()),
    }
    Ok(())
}

pub fn set_background(path: &Path) -> Result<()> {
    if !path.metadata()?.is_file() {
        return Err("请选择一个图片文件。".into());
    }
    // WinRT 接收普通绝对路径，无需将 Windows 路径转换为 UTF-8。
    let absolute = std::path::absolute(path)?;
    let wide: Vec<u16> = absolute.as_os_str().encode_wide().collect();
    unsafe { RoInitialize(RO_INIT_MULTITHREADED)? };
    let _apartment = WinRtApartment;
    let file = StorageFile::GetFileFromPathAsync(&HSTRING::from_wide(&wide)?)?.get()?;
    let personalization = (|| -> windows::core::Result<bool> {
        if !UserProfilePersonalizationSettings::IsSupported()? {
            return Ok(false);
        }
        let settings = UserProfilePersonalizationSettings::Current()?;
        settings.TrySetLockScreenImageAsync(&file)?.get()
    })();
    if !matches!(personalization, Ok(true)) {
        LockScreen::SetImageFileAsync(&file.cast::<IStorageFile>()?)
            .and_then(|operation| operation.get())
            .map_err(|error| format!("Windows 无法应用锁屏图片（{error}）。"))?;
    }
    println!("已应用锁屏图片。按 Win+L 可查看效果。");
    Ok(())
}

struct WinRtApartment;

impl Drop for WinRtApartment {
    fn drop(&mut self) {
        unsafe { RoUninitialize() };
    }
}
