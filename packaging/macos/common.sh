# Sourced by the other scripts in this folder. They are written for a Mac with the Xcode command line tools and have
# not been run yet (docs/BUILDING.md, "macOS"). Nothing here holds a secret: identities come from the environment.

ROOT=$(cd "$(dirname "$0")/../.." && pwd)
OUT="$ROOT/target/packaging"
APP_NAME="RunHarvester Node"
APP="$OUT/$APP_NAME.app"
VERSION=${1:-$(awk -F'"' '/^version = /{print $2; exit}' "$ROOT/Cargo.toml")}

fail() {
    echo "error: $*" >&2
    exit 1
}

require_macos() {
    [ "$(uname -s)" = Darwin ] || fail "this script runs only on macOS (it needs $1)"
}

# require_var NAME "what it holds"
require_var() {
    eval "value=\${$1:-}"
    [ -n "$value" ] || fail "set $1 ($2)"
}

require_app() {
    [ -d "$APP" ] || fail "missing $APP; run packaging/macos/build-app.sh first"
}
