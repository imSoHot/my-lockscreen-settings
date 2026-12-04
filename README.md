# MyLockScreen

这是一个适用于 Windows 10/11 的 Rust 程序。请在准备修改设置的 Windows 用户会话中运行。

在 [GitHub Releases](https://github.com/imSoHot/my-lockscreen-settings/releases/latest) 下载 MyLockScreen 的 Windows 可执行文件，双击打开。用「浏览…」选择图片，再点击「应用锁屏」。程序只更换锁屏背景。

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




构建后也可以直接在终端使用 `target\release\lockscreen-settings.exe`，传入双横线之后的参数。

应用锁屏图片后可按 **Win + L** 查看。锁屏图片由 Windows 个性化接口设置，能否应用取决于系统支持和设备策略。
