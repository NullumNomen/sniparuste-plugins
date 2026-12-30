# Text recognition (macOS)

Plugin for [Sniparuste for macOS](https://github.com/NullumNomen/sniparuste-macos), the
screenshot and pin tool. It uses the Vision framework built into macOS, so nothing leaves your
Mac and there is no model to download.

## Install

You need macOS 14 or later on Apple silicon.

1. Download `ocr-macos-….zip` from the [releases](https://github.com/NullumNomen/sniparuste-plugins/releases) and unpack it.
2. In Sniparuste, choose **Settings › Manage plugins › Open plugins folder** and move the folder `ocr-macos` there.
3. The program is not notarized by Apple. If you trust it, let macOS run it:

   ```sh
   xattr -dr com.apple.quarantine ~/Library/Application\ Support/Sniparuste/plugins/ocr-macos
   ```

The snipping toolbar and the menu of pins now offer **Recognize text**. The text goes to
the clipboard.

## What to expect

It reads the languages of your system settings, and Chinese, Japanese and English in any case.
A normal snip takes well under a second. The first one can take half a minute or more.
Check what matters: single characters can be wrong, and spaces between Chinese and English vary.

## Build

You need the Xcode command line tools.

```sh
./build.sh
```

This makes `sniparuste-ocr` in this folder, which is then ready to be used as a plugin.

## Without Sniparuste

The program reads a PNG from standard input and writes UTF-8 text to standard output:

```sh
sniparuste-ocr < picture.png
sniparuste-ocr --lang ja-JP < picture.png
```
