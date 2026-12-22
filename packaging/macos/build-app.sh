#!/bin/sh
set -eu

ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
cd "$ROOT"

cargo build --release
APP="target/macos/Personal Finance Manager.app"
mkdir -p "$APP/Contents/MacOS"
cp target/release/personal-finance-manager "$APP/Contents/MacOS/personal-finance-manager"
VERSION=$(cargo pkgid | sed 's/.*@//')

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key>
    <string>Personal Finance Manager</string>
    <key>CFBundleDisplayName</key>
    <string>Personal Finance Manager</string>
    <key>CFBundleIdentifier</key>
    <string>com.personalfinancemanager.app</string>
    <key>CFBundleVersion</key>
    <string>$VERSION</string>
    <key>CFBundleShortVersionString</key>
    <string>$VERSION</string>
    <key>CFBundleExecutable</key>
    <string>personal-finance-manager</string>
    <key>LSMinimumSystemVersion</key>
    <string>11.0</string>
    <key>LSUIElement</key>
    <true/>
</dict>
</plist>
PLIST
