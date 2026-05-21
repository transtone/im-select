# im-select Windows Rust 版

这个分支将 Windows 输入法切换工具改写为 Rust workspace。它主要用于命令行切换输入法，尤其是 VSCodeVim 的 `autoSwitchInputMethod` 功能。

[English](./README.md) | [简体中文](./README_CN.md)

## 工具

本 workspace 会构建两个可执行文件：

- `im-select.exe`：按 locale ID 切换当前前台窗口的 Windows 键盘布局，对应原 Windows 版 `im-select`。
- `im-select-mspy.exe`：检测并切换微软拼音内部模式，例如中文模式和英语模式。适合 Windows 10/11 未安装独立英文键盘布局的场景。

## 构建

安装 Rust 工具链后，在仓库根目录执行：

```shell
cargo build --workspace --release
```

release 产物位置：

```text
target/release/im-select.exe
target/release/im-select-mspy.exe
```

只做编译检查：

```shell
cargo check --workspace
```

## im-select.exe

获取当前前台窗口键盘 locale：

```shell
target/release/im-select.exe
```

切换当前前台窗口键盘 locale：

```shell
target/release/im-select.exe 1033
```

常见 locale ID：

- `1033`：英语（美国）
- `2052`：中文（简体，中国）

VSCodeVim 配置示例：

```json
{
  "vim.autoSwitchInputMethod.enable": true,
  "vim.autoSwitchInputMethod.defaultIM": "1033",
  "vim.autoSwitchInputMethod.obtainIMCmd": "C:\\path\\to\\im-select.exe",
  "vim.autoSwitchInputMethod.switchIMCmd": "C:\\path\\to\\im-select.exe {im}"
}
```

## im-select-mspy.exe

`im-select-mspy.exe` 面向微软拼音。它通过 Windows UI Automation 读取任务栏输入法指示器，在目标模式和当前模式不一致时发送快捷键完成切换。

获取当前微软拼音模式：

```shell
target/release/im-select-mspy.exe
```

切换到目标模式：

```shell
target/release/im-select-mspy.exe 英语模式
```

支持的参数：

```text
-t=<任务栏名称>
-i=<输入法指示器捕获正则>
-k=<切换快捷键>
```

默认值：

```text
-t=任务栏
-i=托盘输入指示器\s+(\w+)
-k=shift
```

如果系统 UI 语言不是简体中文，或者使用其他输入法，可以用 UI Automation 检查工具查看任务栏输入法指示器名称，并调整 `-t` 或 `-i`。

VSCodeVim 配置示例：

```json
{
  "vim.autoSwitchInputMethod.enable": true,
  "vim.autoSwitchInputMethod.defaultIM": "英语模式",
  "vim.autoSwitchInputMethod.obtainIMCmd": "C:\\path\\to\\im-select-mspy.exe",
  "vim.autoSwitchInputMethod.switchIMCmd": "C:\\path\\to\\im-select-mspy.exe {im}"
}
```

## 说明

- `im-select.exe` 面向 Windows 键盘布局。
- `im-select-mspy.exe` 面向微软拼音内部模式，非中文系统可能需要调整参数。
- `target/` 是构建产物，不应提交。

## License

MIT

