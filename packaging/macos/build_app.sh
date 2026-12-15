#!/usr/bin/env bash
# Crea "Calculadora Rust.app" a partir del binario de release.
# Uso (desde la raíz del repo, en macOS):  bash packaging/macos/build_app.sh
set -euo pipefail

APP_NAME="Calculadora Rust"
BIN_NAME="calculadora_rust"
VERSION="$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)"

CONTENTS="$APP_NAME.app/Contents"
mkdir -p "$CONTENTS/MacOS" "$CONTENTS/Resources"

cp "target/release/$BIN_NAME" "$CONTENTS/MacOS/$BIN_NAME"
cp assets/icon.icns "$CONTENTS/Resources/icon.icns"

cat > "$CONTENTS/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key>
    <string>$APP_NAME</string>
    <key>CFBundleDisplayName</key>
    <string>$APP_NAME</string>
    <key>CFBundleIdentifier</key>
    <string>io.github.rocan2007yt.calculadora_rust</string>
    <key>CFBundleVersion</key>
    <string>$VERSION</string>
    <key>CFBundleShortVersionString</key>
    <string>$VERSION</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleIconFile</key>
    <string>icon.icns</string>
    <key>LSMinimumSystemVersion</key>
    <string>11.0</string>
    <key>NSHighResolutionCapable</key>
    <true/>
</dict>
</plist>
PLIST

# Firma ad-hoc: sin esto, macOS (Apple Silicon) puede negarse a ejecutar
# el binario. No sustituye a la firma con certificado de desarrollador.
codesign --force --deep --sign - "$APP_NAME.app" || true

echo "Creada $APP_NAME.app"
