#!/bin/sh
# Makes desk-spiders.app in the folder of the build: no terminal and no place in the Dock, only an icon in the menu bar.
# It is signed only for this Mac; after every new build macOS asks for the leave to see the screen anew.
set -e
cd "$(dirname "$0")/.."
cargo build --release
out="${CARGO_TARGET_DIR:-target}"
app="$out/desk-spiders.app"
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
rm -rf "$app"
mkdir -p "$app/Contents/MacOS"
cp "$out/release/desk-spiders" "$app/Contents/MacOS/desk-spiders"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
	<key>CFBundleIdentifier</key><string>desk-spiders.app</string>
	<key>CFBundleName</key><string>desk-spiders</string>
	<key>CFBundleExecutable</key><string>desk-spiders</string>
	<key>CFBundlePackageType</key><string>APPL</string>
	<key>CFBundleShortVersionString</key><string>$version</string>
	<key>CFBundleVersion</key><string>$version</string>
	<key>LSMinimumSystemVersion</key><string>11.0</string>
	<key>LSUIElement</key><true/>
</dict></plist>
PLIST
codesign --force --sign - "$app"
echo "$app"
