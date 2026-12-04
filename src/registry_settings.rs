use std::{error::Error, io, os::windows::ffi::OsStrExt, path::Path};
use windows_sys::Win32::{
    Foundation::{CloseHandle, HWND},
    System::Threading::{GetExitCodeProcess, WaitForSingleObject, INFINITE},
    UI::{
        Shell::{ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW},
        WindowsAndMessaging::{MB_ICONERROR, SW_SHOWNORMAL},
    },
};
use winreg::{enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_WOW64_64KEY, KEY_WRITE}, RegKey};

pub const MACHINE_ARGUMENT: &str = "--apply-machine-registry-settings";

type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub fn run_machine_helper() -> ! {
    match apply_machine() {
        Ok(()) => std::process::exit(0),
        Err(error) => {
            crate::window::notice(0, &format!("计算机注册表设置写入失败：{error}"), MB_ICONERROR);
            std::process::exit(1);
        }
    }
}

fn apply_machine() -> Result<()> {
    let machine = RegKey::predef(HKEY_LOCAL_MACHINE);
    let create = |path| machine.create_subkey_with_flags(path, KEY_WRITE | KEY_WOW64_64KEY)
        .map(|(key, _)| key)
        .map_err(|error| format!("{path}：{error}"));

    let logon = create(r"SOFTWARE\Policies\Microsoft\Windows\System")?;
    create(r"SOFTWARE\Microsoft\Windows\CurrentVersion\PersonalizationCSP")?;
    let power = create(r"SYSTEM\CurrentControlSet\Control\Power\PowerSettings\7516b95f-f776-4464-8c53-06167f40cc99\8EC4B3A5-6868-48c2-BE75-4F3044BE88A7")?;
    logon.set_value("DisableAcrylicBackgroundOnLogon", &1u32)
        .map_err(|error| format!("DisableAcrylicBackgroundOnLogon：{error}"))?;
    power.set_value("Attributes", &2u32)
        .map_err(|error| format!("Attributes：{error}"))?;
    Ok(())
}

pub fn apply_machine_elevated(owner: HWND) -> Result<()> {
    let executable: Vec<u16> = std::env::current_exe()?.as_os_str()
        .encode_wide().chain(Some(0)).collect();
    let verb = crate::window::wide("runas");
    let argument = crate::window::wide(MACHINE_ARGUMENT);
    let mut launch = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        hwnd: owner,
        lpVerb: verb.as_ptr(),
        lpFile: executable.as_ptr(),
        lpParameters: argument.as_ptr(),
        nShow: SW_SHOWNORMAL as i32,
        ..unsafe { std::mem::zeroed() }
    };
    unsafe {
        if ShellExecuteExW(&mut launch) == 0 {
            let error = io::Error::last_os_error();
            if error.raw_os_error() == Some(1223) {
                return Err("已取消管理员授权。".into());
            }
            return Err(error.into());
        }
        if launch.hProcess == 0 {
            return Err("未能取得管理员进程状态。".into());
        }
        let mut code = 0;
        let finished = WaitForSingleObject(launch.hProcess, INFINITE) == 0
            && GetExitCodeProcess(launch.hProcess, &mut code) != 0;
        let error = io::Error::last_os_error();
        CloseHandle(launch.hProcess);
        if !finished {
            return Err(error.into());
        }
        if code != 0 {
            return Err(format!("计算机注册表设置未全部写入（退出码 {code}）。").into());
        }
    }
    Ok(())
}

pub fn apply_user(screensaver: &Path) -> Result<()> {
    let desktop = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey_with_flags(r"Control Panel\Desktop", KEY_WRITE)?;
    for (name, value) in [
        ("ScreenSaveActive", "1"),
        ("LockScreenAutoLockActive", "0"),
        ("ScreenSaveTimeOut", "600"),
        ("ScreenSaverIsSecure", "1"),
    ] {
        desktop.set_value(name, &value.to_owned())
            .map_err(|error| format!("当前用户设置 {name} 写入失败：{error}"))?;
    }
    desktop.set_value("SCRNSAVE.EXE", &screensaver.as_os_str().to_owned())?;
    unsafe {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            SendMessageTimeoutW, SMTO_ABORTIFHUNG, WM_SETTINGCHANGE,
        };
        let section = crate::window::wide(r"Control Panel\Desktop");
        const HWND_BROADCAST: HWND = 0xffff;
        SendMessageTimeoutW(HWND_BROADCAST, WM_SETTINGCHANGE, 0, section.as_ptr() as isize,
            SMTO_ABORTIFHUNG, 1000, std::ptr::null_mut());
    }
    Ok(())
}
