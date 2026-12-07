#!/bin/sh
# Builds RunHarvester_Node-<version>-x86_64.AppImage from target/release/rh-node-app and rh-node.
#   packaging/linux/build-appimage.sh 0.2.0
# Needs appimagetool on PATH (https://github.com/AppImage/appimagetool) and packaging/linux/runharvester-node.png.
# The AppImage updates itself by replacing $APPIMAGE (rh-node-update, Platform::LinuxAppImage), so users keep it in
# a directory they can write, such as ~/Applications.
set -eu

VERSION=${1:?usage: build-appimage.sh <version>}
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
DIST="$ROOT/target/release"
OUT="$ROOT/target/packaging"
APPDIR="$OUT/RunHarvester_Node.AppDir"
ARTIFACT="$OUT/RunHarvester_Node-$VERSION-x86_64.AppImage"
ICON="$ROOT/packaging/linux/runharvester-node.png"

[ -f "$ICON" ] || { echo "missing $ICON (appimagetool requires an icon)" >&2; exit 1; }

rm -rf "$APPDIR"
mkdir -p "$APPDIR/usr/bin"

install -m 0755 "$DIST/rh-node-app" "$APPDIR/usr/bin/rh-node-app"
install -m 0755 "$DIST/rh-node" "$APPDIR/usr/bin/rh-node"
cp "$ICON" "$APPDIR/runharvester-node.png"

printf '%s\n' '#!/bin/sh' \
    'HERE=$(dirname "$(readlink -f "$0")")' \
    'exec "$HERE/usr/bin/rh-node-app" "$@"' > "$APPDIR/AppRun"
chmod 0755 "$APPDIR/AppRun"

printf '%s\n' '[Desktop Entry]' \
    'Type=Application' \
    'Name=RunHarvester Node' \
    'Exec=rh-node-app' \
    'Icon=runharvester-node' \
    'Categories=Network;' \
    "X-AppImage-Version=$VERSION" > "$APPDIR/runharvester-node.desktop"

ARCH=x86_64 appimagetool "$APPDIR" "$ARTIFACT"
echo "$ARTIFACT"
