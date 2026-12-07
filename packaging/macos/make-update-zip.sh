#!/bin/sh
# Zips the app (signed, notarized and stapled, unless RH_NODE_MACOS_UNSIGNED=1): the macOS artifact of the updater (manifest key macos-universal).
#   packaging/macos/make-update-zip.sh [version]
# `ditto --keepParent` keeps the bundle name at the top of the archive, which is what the updater unpacks.
set -eu

. "$(dirname "$0")/common.sh"

require_macos "ditto and stapler"
require_app

# RH_NODE_MACOS_UNSIGNED=1 packs a bundle without a Developer ID (the GitHub release build, which has none).
if [ "${RH_NODE_MACOS_UNSIGNED:-0}" != 1 ]; then
    xcrun stapler validate "$APP" || fail "$APP is not stapled; run sign.sh and notarize.sh before zipping"
fi

ARTIFACT="$OUT/RunHarvester-Node-$VERSION-macos-universal.zip"

rm -f "$ARTIFACT"
ditto -c -k --keepParent "$APP" "$ARTIFACT"

echo "$ARTIFACT"
