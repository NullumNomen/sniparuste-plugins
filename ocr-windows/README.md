# Text recognition (Windows)

Plugin for [Sniparuste](https://github.com/NullumNomen/sniparuste), the
screenshot and pin tool. It uses the engine built into Windows, so nothing leaves your
computer and there is no model to download.

## Install

You need Sniparuste 0.3.0 or later.

1. Download `ocr-windows-….zip` from the [releases](https://github.com/NullumNomen/sniparuste-plugins/releases).
2. Unpack it next to `sniparuste.exe`, so that you get `plugins\ocr-windows\plugin.toml`.
3. Restart Sniparuste.

The snipping toolbar and the menu of pins now offer **Recognize text**. The text goes to
the clipboard.

## What to expect

The engine reads the languages installed in Windows. The plugin tries up to four of them,
picks Chinese or Japanese by itself, enlarges small text, and removes the spaces the engine
puts between Chinese and Japanese characters.

Characters read correctly in 25 generated pictures, with text 12 to 28 pixels high and only
Chinese and Japanese installed:

| Text | Correct |
| :-- | --: |
| Japanese sentences | 96 % |
| Chinese mixed with English | 95 % |
| Chinese | 91 % |
| Short Japanese headings | 86 % |
| English | 84 % |

- Small text is the hardest: Chinese at 12 pixels came out only about 70 % right.
- If you read much English, add English under *Settings › Time & language › Language*.
- Check what matters. `l` and `I`, or a missing full stop, are easy to overlook.

A normal snip takes about 0.2 seconds, a 4K screen full of text about 4.5 seconds (Intel N97).

## Without Sniparuste

The program reads a PNG from standard input and writes UTF-8 text to standard output. In
`cmd` or a Unix-like shell:

```
sniparuste-ocr.exe < picture.png
sniparuste-ocr.exe --lang ja < picture.png
```
