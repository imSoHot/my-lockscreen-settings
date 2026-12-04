#[cfg(not(windows))]
fn main() -> std::process::ExitCode {
    eprintln!("此程序需要 Windows 10 或 Windows 11。");
    std::process::ExitCode::FAILURE
}

#[cfg(windows)]
mod app;

#[cfg(windows)]
fn main() -> std::process::ExitCode {
    match app::run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("操作失败：{error}");
            std::process::ExitCode::FAILURE
        }
    }
}
