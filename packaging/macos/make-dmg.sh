#!/bin/sh
# Builds the disk image for manual downloads from the stapled app: the app and an Applications shortcut.
#   packaging/macos/make-dmg.sh [version]
# The updater never installs the .dmg. The app refuses to update itself while it runs from the mounted image, so
# the owner drags it to Applications first.
set -eu

. "$(dirname "$0")/common.sh"

require_macos "hdiutil"
require_app

# RH_NODE_MACOS_UNSIGNED=1 packs a bundle without a Developer ID (the GitHub release build, which has none).
if [ "${RH_NODE_MACOS_UNSIGNED:-0}" != 1 ]; then
    xcrun stapler validate "$APP" || fail "$APP is not stapled; run sign.sh and notarize.sh before the disk image"
fi

STAGING="$OUT/dmg-staging"
ARTIFACT="$OUT/RunHarvester-Node-$VERSION-macos-universal.dmg"

rm -rf "$STAGING" "$ARTIFACT"
mkdir -p "$STAGING"
ditto "$APP" "$STAGING/$APP_NAME.app"
ln -s /Applications "$STAGING/Applications"

hdiutil create -volname "$APP_NAME" -srcfolder "$STAGING" -ov -format UDZO "$ARTIFACT"
rm -rf "$STAGING"

echo "$ARTIFACT"
