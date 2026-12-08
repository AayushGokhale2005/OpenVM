#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
if [ "$(uname -s)" != Darwin ]; then
  echo 'This bundler creates a macOS .app; use the native binaries on Linux.' >&2
  exit 1
fi
profile=release
if [ "${1:-}" = --debug ]; then
  profile=debug
  cargo build --workspace
else
  cargo build --workspace --release
fi
app=native-dist/OpenVM.app
mkdir -p "$app/Contents/MacOS"
mkdir -p "$app/Contents/Resources"
cp assets/openvm.icns "$app/Contents/Resources/OpenVM.icns"
cp "target/$profile/openvm-desktop" "$app/Contents/MacOS/openvm-desktop"
cp "target/$profile/openvm" "$app/Contents/MacOS/openvm"
cat > "$app/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>openvm-desktop</string>
<key>CFBundleIdentifier</key><string>org.openvm.desktop</string>
<key>CFBundleName</key><string>OpenVM</string>
<key>CFBundleDisplayName</key><string>OpenVM</string>
<key>CFBundleIconFile</key><string>OpenVM.icns</string>
<key>CFBundleVersion</key><string>0.2.0</string>
<key>CFBundleShortVersionString</key><string>0.2.0</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>LSMinimumSystemVersion</key><string>12.0</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
codesign --force --deep --sign - "$app"
printf 'Built %s\n' "$app"
