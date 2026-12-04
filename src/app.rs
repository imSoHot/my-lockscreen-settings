use std::{
    env,
    error::Error,
    ffi::{OsStr, OsString},
    io::ErrorKind,
    os::windows::ffi::OsStrExt,
    os::windows::process::CommandExt,
    path::Path,
    process::Command,
};
use windows::{
    core::{HSTRING, Interface},
    Storage::{IStorageFile, StorageFile},
    System::UserProfile::{LockScreen, UserProfilePersonalizationSettings},
    Win32::System::WinRT::{RoInitialize, RoUninitialize, RO_INIT_MULTITHREADED},
    Win32::UI::WindowsAndMessaging::{
        SystemParametersInfoW, SPI_SETSCREENSAVEACTIVE, SPI_SETSCREENSAVESECURE,
        SPI_SETSCREENSAVETIMEOUT, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE,
        SYSTEM_PARAMETERS_INFO_ACTION,
    },
};
use winreg::{enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE}, RegKey};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const HELP: &str = "用法
  lockscreen-settings background <图片路径>
  lockscreen-settings screensaver <分钟|off>
  lockscreen-settings display <ac|dc> <分钟|off>
  lockscreen-settings --help

screensaver 恢复时要求登录。display 的 ac 为接通电源，dc 为电池。";

pub fn run() -> Result<()> {
    let args: Vec<OsString> = env::args_os().skip(1).collect();
    match args.as_slice() {
        [] => println!("{HELP}"),
        [command] if command == "--help" || command == "-h" => println!("{HELP}"),
        [command, path] if command == "background" => set_background(Path::new(path))?,
        [command, value] if command == "screensaver" => set_screensaver(value)?,
        [command, source, value] if command == "display" => set_display(source, value)?,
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

fn minutes(value: &OsStr) -> Result<u32> {
    if value == "off" {
        return Ok(0);
    }
    let maximum = i32::MAX as u32 / 60;
    value
        .to_str()
        .and_then(|value| value.parse::<u32>().ok())
        .filter(|&value| (1..=maximum).contains(&value))
        .ok_or_else(|| format!("请输入 1 到 {maximum} 之间的整数分钟，或输入 off。").into())
}

fn set_parameter(action: SYSTEM_PARAMETERS_INFO_ACTION, value: u32, description: &str) -> Result<()> {
    // 此处使用的 SPI_SET 操作从 uiParam 接收数值，pvParam 保持为空。
    unsafe { SystemParametersInfoW(action, value, None, SPIF_UPDATEINIFILE | SPIF_SENDCHANGE) }
        .map_err(|error| {
            if error.code().0 as u32 != 0x8007_04EC {
                return format!("{description}失败：{error}");
            }
            let mut message = format!("{description}被 Windows 策略阻止（0x800704EC）。");
            let timeout = RegKey::predef(HKEY_LOCAL_MACHINE)
                .open_subkey("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Policies\\System")
                .and_then(|policy| policy.get_value::<u32, _>("InactivityTimeoutSecs"));
            if let Ok(seconds) = timeout {
                if seconds > 0 {
                    message.push_str(&format!("\n此电脑配置了 {seconds} 秒的空闲锁定策略。"));
                }
            }
            message.push_str("\n如需调整，请联系设备管理员。");
            message
        })?;
    Ok(())
}

pub fn set_screensaver(value: &OsStr) -> Result<()> {
    let minutes = minutes(value)?;
    if minutes == 0 {
        set_parameter(SPI_SETSCREENSAVEACTIVE, 0, "停用屏保")?;
        println!("已关闭屏幕保护。");
        return Ok(());
    }

    let desktop = RegKey::predef(HKEY_CURRENT_USER).open_subkey("Control Panel\\Desktop")?;
    let configured: String = match desktop.get_value("SCRNSAVE.EXE") {
        Ok(path) => path,
        Err(error) if error.kind() == ErrorKind::NotFound => String::new(),
        Err(error) => return Err(error.into()),
    };
    if configured.trim().is_empty() {
        let blank = windows_tool("scrnsave.scr")?;
        if !blank.is_file() {
            return Err("找不到系统空白屏保，请先在 Windows 屏幕保护程序设置中选择一个屏保。".into());
        }
        use winreg::enums::KEY_SET_VALUE;
        let desktop = RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey_with_flags("Control Panel\\Desktop", KEY_SET_VALUE)?;
        desktop.set_value("SCRNSAVE.EXE", &blank.to_string_lossy().into_owned())?;
    }

    set_screensaver_timeout(minutes)?;
    set_screensaver_secure()?;
    set_parameter(SPI_SETSCREENSAVEACTIVE, 1, "启用屏保")?;
    println!("已设置空闲 {minutes} 分钟后启动屏保，恢复时要求登录。");
    Ok(())
}

pub fn set_screensaver_timeout(minutes: u32) -> Result<()> {
    set_parameter(SPI_SETSCREENSAVETIMEOUT, minutes * 60, "修改屏保等待时间")
}

pub fn set_screensaver_secure() -> Result<()> {
    set_parameter(SPI_SETSCREENSAVESECURE, 1, "设置屏保恢复时要求登录")
}

fn windows_tool(name: &str) -> Result<std::path::PathBuf> {
    let windows = env::var_os("SystemRoot").ok_or("缺少 SystemRoot 环境变量。")?;
    Ok(Path::new(&windows).join("System32").join(name))
}

pub fn set_locked_display_timeout_ac() -> Result<()> {
    let powercfg = windows_tool("powercfg.exe")?;
    let active = Command::new(&powercfg)
        .creation_flags(0x0800_0000)
        .arg("/getactivescheme")
        .output()?;
    if !active.status.success() {
        return Err(format!("读取当前电源计划失败（{}）。", active.status).into());
    }
    let output = String::from_utf8_lossy(&active.stdout);
    let scheme = output.split_ascii_whitespace().find(|word| {
        word.len() == 36 && word.bytes().enumerate().all(|(index, byte)| {
            if matches!(index, 8 | 13 | 18 | 23) { byte == b'-' } else { byte.is_ascii_hexdigit() }
        })
    }).ok_or("无法识别当前电源计划。")?;
    let write = Command::new(&powercfg)
        .creation_flags(0x0800_0000)
        .args(["/setacvalueindex", scheme, "SUB_VIDEO", "8ec4b3a5-6868-48c2-be75-4f3044be88a7", "3600"])
        .status()?;
    if !write.success() {
        return Err(format!("设置锁定后关屏超时失败（{write}）。").into());
    }
    let apply = Command::new(powercfg)
        .creation_flags(0x0800_0000)
        .args(["/setactive", scheme])
        .status()?;
    if !apply.success() {
        return Err(format!("锁定后关屏超时已写入，但重新应用电源计划失败（{apply}）。").into());
    }
    Ok(())
}

pub fn set_display(source: &OsStr, value: &OsStr) -> Result<()> {
    let (setting, label) = match source.to_str() {
        Some("ac") => ("monitor-timeout-ac", "接通电源"),
        Some("dc") => ("monitor-timeout-dc", "电池供电"),
        _ => return Err("电源类型必须为 ac 或 dc。".into()),
    };
    let minutes = minutes(value)?;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let status = Command::new(windows_tool("powercfg.exe")?)
        .creation_flags(CREATE_NO_WINDOW)
        .args(["/change", setting, &minutes.to_string()])
        .status()?;
    if !status.success() {
        return Err(format!("powercfg 执行失败（{status}）。").into());
    }
    if minutes == 0 {
        println!("已关闭{label}时的显示器空闲关屏。");
    } else {
        println!("已设置{label}时空闲 {minutes} 分钟关闭显示器。");
    }
    Ok(())
}
