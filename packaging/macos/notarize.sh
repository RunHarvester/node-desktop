#!/bin/sh
# Sends the signed app to Apple's notary service, waits for the verdict and staples the ticket to the bundle.
#   APPLE_NOTARY_PROFILE=<profile> packaging/macos/notarize.sh
# The profile is created once with `xcrun notarytool store-credentials "<profile>" --apple-id ... --team-id
# "$APPLE_TEAM_ID"`; it lives in the keychain, so no password appears here or in the repository.
set -eu

. "$(dirname "$0")/common.sh"

require_macos "xcrun notarytool and stapler"
require_var APPLE_NOTARY_PROFILE "name of the notarytool keychain profile"
require_app

SUBMISSION="$OUT/notarize-$$.zip"

trap 'rm -f "$SUBMISSION"' EXIT

ditto -c -k --keepParent "$APP" "$SUBMISSION"
xcrun notarytool submit "$SUBMISSION" --keychain-profile "$APPLE_NOTARY_PROFILE" --wait
xcrun stapler staple "$APP"

echo "notarized and stapled $APP"
