# Sniparuste plugins

Plugins for [Sniparuste](https://github.com/NullumNomen/sniparuste), the screenshot and pin
tool. Each one adds a button to the snipping toolbar and an entry to the menu of pins.

| Plugin | Category | System | What it does |
| :-- | :-- | :-- | :-- |
| [ocr-windows](ocr-windows) | Text recognition | Windows | Recognizes text with the engine built into Windows. Works offline. |

## Install

You need Sniparuste 0.3.0 or later. Download the zip of a plugin from the **Releases** page,
unpack it next to `sniparuste.exe` and restart Sniparuste. You should get, for example,
`plugins\ocr-windows\plugin.toml`.

Plugins are ordinary programs, so install only those you trust.

## Adding a plugin

Each plugin has its own folder with a `plugin.toml`, as described in the
[Sniparuste README](https://github.com/NullumNomen/sniparuste#plugins). Set `category` and `os` there,
and list the folder in `Cargo.toml` and in the table above.

```powershell
cargo test --workspace
cargo build --workspace --release
```

A tag such as `ocr-windows-v0.1.0`, made of the folder and the version, releases that plugin.

## License

[MIT](LICENSE)
