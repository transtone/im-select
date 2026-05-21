# im-select, rewritten in Rust

This branch keeps the input-method tools as Rust implementations. It is intended for command-line input method switching, especially for VSCodeVim's `autoSwitchInputMethod` feature.

[English](./README.md) | [简体中文](./README_CN.md)

## Tools

The Windows workspace builds two executables:

- `im-select.exe`: switches the active Windows keyboard layout by locale ID. This is the Rust rewrite of the original Windows `im-select`.
- `im-select-mspy.exe`: detects and switches Microsoft Pinyin's internal input mode, such as Chinese mode and English mode. This is useful on Windows 10/11 systems that do not install a separate English keyboard layout.

The macOS crate builds one executable:

- `im-select`: gets or switches the current macOS keyboard input source by input source ID. This is the Rust rewrite of the original macOS `im-select`.

## Build

Install the Rust toolchain, then build the Windows tools from the repository root:

```shell
cargo build --workspace --release
```

The release executables are generated at:

```text
target/release/im-select.exe
target/release/im-select-mspy.exe
```

For a quick compile check:

```shell
cargo check --workspace
```

Build the macOS tool on macOS from its crate directory:

```shell
cd macos
cargo build --release
```

The macOS release executable is generated at:

```text
macos/target/release/im-select
```

## im-select.exe

Get the current foreground window keyboard locale:

```shell
target/release/im-select.exe
```

Switch the foreground window keyboard locale:

```shell
target/release/im-select.exe 1033
```

Common locale IDs:

- `1033`: English (United States)
- `2052`: Chinese (Simplified, China)

Example VSCodeVim configuration:

```json
{
  "vim.autoSwitchInputMethod.enable": true,
  "vim.autoSwitchInputMethod.defaultIM": "1033",
  "vim.autoSwitchInputMethod.obtainIMCmd": "C:\\path\\to\\im-select.exe",
  "vim.autoSwitchInputMethod.switchIMCmd": "C:\\path\\to\\im-select.exe {im}"
}
```

## im-select-mspy.exe

`im-select-mspy.exe` is designed for Microsoft Pinyin. It uses Windows UI Automation to read the taskbar input indicator, then sends a key sequence when the requested mode differs from the current mode.

Get the current Microsoft Pinyin mode:

```shell
target/release/im-select-mspy.exe
```

Switch to a target mode:

```shell
target/release/im-select-mspy.exe 英语模式
```

Supported options:

```text
-t=<taskbar name>
-i=<input indicator capture regex>
-k=<switch key sequence>
```

Defaults:

```text
-t=任务栏
-i=托盘输入指示器\s+(\w+)
-k=shift
```

For non-Chinese Windows UI languages or different input methods, inspect the taskbar input indicator with a UI Automation inspection tool and adjust `-t` or `-i`.

Example VSCodeVim configuration:

```json
{
  "vim.autoSwitchInputMethod.enable": true,
  "vim.autoSwitchInputMethod.defaultIM": "英语模式",
  "vim.autoSwitchInputMethod.obtainIMCmd": "C:\\path\\to\\im-select-mspy.exe",
  "vim.autoSwitchInputMethod.switchIMCmd": "C:\\path\\to\\im-select-mspy.exe {im}"
}
```

## Notes

- `im-select.exe` works with Windows keyboard layouts.
- `im-select-mspy.exe` works with Microsoft Pinyin's internal mode and may need option tuning on non-Chinese systems.
- `target/` is build output and should not be committed.

## im-select on macOS

Get the current keyboard input source ID:

```shell
macos/target/release/im-select
```

Switch the current keyboard input source:

```shell
macos/target/release/im-select com.apple.keylayout.ABC
```

Example VSCodeVim configuration:

```json
{
  "vim.autoSwitchInputMethod.enable": true,
  "vim.autoSwitchInputMethod.defaultIM": "com.apple.keylayout.ABC",
  "vim.autoSwitchInputMethod.obtainIMCmd": "/path/to/im-select",
  "vim.autoSwitchInputMethod.switchIMCmd": "/path/to/im-select {im}"
}
```

Common input source IDs include `com.apple.keylayout.ABC` and `com.apple.inputmethod.SCIM.ITABC`.

## License

MIT
