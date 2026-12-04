# MyLockScreen

这是一个适用于 Windows 10/11 的 Rust 程序。请在准备修改设置的 Windows 用户会话中运行。

在 [GitHub Releases](https://github.com/imSoHot/my-lockscreen-settings/releases/latest) 下载 MyLockScreen 的 Windows 可执行文件，双击打开。用「浏览…」选择图片，再点击「应用锁屏」。程序更换锁屏背景，同时设置屏保等待 15 分钟、恢复时显示登录屏幕，并将当前电源计划中接通电源时的普通关屏与锁定后关屏超时均设为 60 分钟。屏保类型和启用状态沿用当前设置，睡眠和电池供电设置也沿用系统当前值。

在「LOGO 图片」栏可另选一张 PNG、JPEG 或 BMP 图片。LOGO 等比缩放至背景图宽度的 25% 以内，并放在右下角。点击「预览」可查看合成图，满意后点击「应用锁屏」。使用「清空 LOGO」可恢复纯背景图。

## 命令行

在包含 `Cargo.toml` 的目录中使用 Cargo 构建。

```text
cargo build --release
cargo run --release -- --help
```

| 功能 | 命令示例 |
| --- | --- |
| 更换锁屏背景 | `cargo run --release -- background "C:\Pictures\lock.jpg"` |
| 空闲 5 分钟启动屏保，恢复时要求登录 | `cargo run --release -- screensaver 5` |
| 停用屏保 | `cargo run --release -- screensaver off` |
| 接通电源时空闲 15 分钟关屏 | `cargo run --release -- display ac 15` |
| 电池供电时空闲 5 分钟关屏 | `cargo run --release -- display dc 5` |
| 接通电源时停用空闲关屏 | `cargo run --release -- display ac off` |

构建后也可以直接在终端使用 `target\release\lockscreen-settings.exe`，传入双横线之后的参数。

应用锁屏图片后可按 **Win + L** 查看。锁屏图片由 Windows 个性化接口设置，能否应用取决于系统支持和设备策略。屏保命令沿用已选的屏保，未选时使用 Windows 自带的空白屏保。关屏命令修改当前电源计划。
