#!/usr/bin/env bash
# Crea "RustyCalculator.app" a partir del binario de release.
# Uso (desde la raíz del repo, en macOS):  bash packaging/macos/build_app.sh
set -euo pipefail

APP_NAME="RustyCalculator"
BIN_NAME="rustycalculator"
VERSION="$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)"

CONTENTS="$APP_NAME.app/Contents"
mkdir -p "$CONTENTS/MacOS" "$CONTENTS/Resources"

cp "target/release/$BIN_NAME" "$CONTENTS/MacOS/$BIN_NAME"
cp assets/icon.icns "$CONTENTS/Resources/icon.icns"
BUILD_INFO="$(vtool -show-build "$CONTENTS/MacOS/$BIN_NAME")"
MIN_OS="$(printf '%s\n' "$BUILD_INFO" | awk '($1 == "minos" || $1 == "version") && !found {print $2; found=1}')"
[[ "$MIN_OS" =~ ^[0-9]+([.][0-9]+){1,2}$ ]]

cat > "$CONTENTS/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleExecutable</key>
    <string>$BIN_NAME</string>
    <key>CFBundleName</key>
    <string>$APP_NAME</string>
    <key>CFBundleDisplayName</key>
    <string>$APP_NAME</string>
    <key>CFBundleIdentifier</key>
    <string>io.github.rocan2007yt.rustycalculator</string>
    <key>CFBundleVersion</key>
    <string>$VERSION</string>
    <key>CFBundleShortVersionString</key>
    <string>$VERSION</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleIconFile</key>
    <string>icon.icns</string>
    <key>LSMinimumSystemVersion</key>
    <string>$MIN_OS</string>
    <key>NSHighResolutionCapable</key>
    <true/>
</dict>
</plist>
PLIST

# Firma ad-hoc: sin esto, macOS (Apple Silicon) puede negarse a ejecutar
# el binario. No sustituye a la firma con certificado de desarrollador.
codesign --force --sign - "$APP_NAME.app"
codesign --verify --strict "$APP_NAME.app"

echo "Creada $APP_NAME.app"
