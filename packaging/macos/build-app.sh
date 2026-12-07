#!/bin/sh
# Builds the universal (arm64 + x86_64) "RunHarvester Node.app" into target/packaging/.
#   packaging/macos/build-app.sh [version]      (default: the workspace version)
# Needs macOS 11+, rustup and the Xcode command line tools (lipo, iconutil, sips). Order of the release scripts:
# build-app.sh, sign.sh, notarize.sh, make-update-zip.sh, make-dmg.sh (packaging/README.md).
set -eu

. "$(dirname "$0")/common.sh"

require_macos "lipo, iconutil and sips"

for tool in cargo rustup lipo iconutil sips; do
    command -v "$tool" > /dev/null || fail "$tool is not on PATH"
done

TARGETS="aarch64-apple-darwin x86_64-apple-darwin"
ICON="$ROOT/assets/runharvester-node.png"
ICONSET="$OUT/runharvester-node.iconset"

# One build per CPU, both aimed at the macOS 11 baseline of Info.plist (LSMinimumSystemVersion).
rustup target add $TARGETS
for target in $TARGETS; do
    MACOSX_DEPLOYMENT_TARGET=11.0 cargo build --release -p rh-node-app --target "$target"
done

rm -rf "$APP" "$ICONSET"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources" "$ICONSET"

lipo -create -output "$APP/Contents/MacOS/rh-node-app" \
    "$ROOT/target/aarch64-apple-darwin/release/rh-node-app" \
    "$ROOT/target/x86_64-apple-darwin/release/rh-node-app"
chmod 0755 "$APP/Contents/MacOS/rh-node-app"

sed "s/@VERSION@/$VERSION/g" "$ROOT/packaging/macos/Info.plist" > "$APP/Contents/Info.plist"

# The 512 px source has no 1024 px size, so icon_512x512@2x is left out; iconutil accepts that.
for size in 16 32 128 256 512; do
    sips -z "$size" "$size" "$ICON" --out "$ICONSET/icon_${size}x${size}.png" > /dev/null
done
# Retina sizes are drawn from the source too: there is no 64 px plain size to copy icon_32x32@2x from.
for size in 16 32 128 256; do
    double=$((size * 2))
    sips -z "$double" "$double" "$ICON" --out "$ICONSET/icon_${size}x${size}@2x.png" > /dev/null
done
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/runharvester-node.icns"
rm -rf "$ICONSET"

echo "$APP"
