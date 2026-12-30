#!/bin/sh
set -eu
cd "$(dirname "$0")"
swiftc -O -target arm64-apple-macos14.0 main.swift -o sniparuste-ocr
strip sniparuste-ocr
codesign --force --sign - sniparuste-ocr
