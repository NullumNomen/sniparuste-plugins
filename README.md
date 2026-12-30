# Sniparuste plugins

Plugins for Sniparuste, the screenshot and pin tool for
[Windows](https://github.com/NullumNomen/sniparuste) and [macOS](https://github.com/NullumNomen/sniparuste-macos). Each one adds a button to the snipping toolbar and an entry to the menu of pins.

| Plugin | Category | System | What it does |
| :-- | :-- | :-- | :-- |
| [ocr-windows](ocr-windows) | Text recognition | Windows | Recognizes text with the engine built into Windows. Works offline. |
| [ocr-macos](ocr-macos) | Text recognition | macOS | Recognizes text with the Vision framework of macOS. Works offline. |

## Install

**Windows:** you need Sniparuste 0.3.0 or later. Download the zip of a plugin from the **Releases** page,
unpack it next to `sniparuste.exe` and restart Sniparuste. You should get, for example,
`plugins\ocr-windows\plugin.toml`.

**macOS:** see the README of the plugin.

Plugins are ordinary programs, so install only those you trust.

## Adding a plugin

Each plugin has its own folder with a `plugin.toml`, as described in the
[Sniparuste README](https://github.com/NullumNomen/sniparuste#plugins). Set `category` and `os` there,
and list the folder in the table above, and in `Cargo.toml` if it is for Windows. A folder for macOS has a
`build.sh` instead, which puts the program into that folder.

```powershell
cargo test --workspace
cargo build --workspace --release
```

A tag such as `ocr-windows-v0.1.0`, made of the folder and the version, releases that plugin.

## License

[MIT](LICENSE)
