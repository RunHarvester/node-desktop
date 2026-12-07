#!/bin/sh
# Fails when a shipped build configuration enables a development-only feature: `dev-insecure` of rh-tunnel-protocol
# lets plain ws:// and http:// reach private LAN addresses, which no release may do. Checks the feature graph of every
# configuration the release workflow builds, for every target, before anything is built.
#   packaging/check-release-features.sh
set -eu

cd "$(dirname "$0")/.."

failed=0

check() {
    label=$1
    shift
    if cargo tree --locked --target all -e features "$@" | grep -F 'feature "dev-insecure"' >/dev/null; then
        echo "error: $label enables dev-insecure" >&2
        failed=1
    else
        echo "ok: $label"
    fi
}

check "rh-node-app (installer, AppImage, macOS)" -p rh-node-app
check "rh-node-app (Microsoft Store)" -p rh-node-app --no-default-features --features store
check "rh-node (CLI)" -p rh-node

exit "$failed"
