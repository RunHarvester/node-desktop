#!/bin/sh
# Signs target/packaging/RunHarvester Node.app with the hardened runtime and a secure timestamp.
#   APPLE_SIGNING_IDENTITY="Developer ID Application: ... (TEAMID)" packaging/macos/sign.sh
# The identity is a keychain entry of the Apple Developer account; it is never stored in the repository.
set -eu

. "$(dirname "$0")/common.sh"

require_macos "codesign"
require_var APPLE_SIGNING_IDENTITY 'name or hash of a "Developer ID Application" identity in the keychain'
require_app

codesign --force --options runtime --timestamp \
    --entitlements "$ROOT/packaging/macos/entitlements.plist" \
    --sign "$APPLE_SIGNING_IDENTITY" "$APP"
codesign --verify --strict --verbose=2 "$APP"

echo "signed $APP"
