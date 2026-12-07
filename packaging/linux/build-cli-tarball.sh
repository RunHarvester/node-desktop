#!/bin/sh
# Packs the headless binary from target/release/rh-node:
#   rh-node-<version>-linux-x86_64.tar.gz  for people (binary + docs/HEADLESS.md)
#   rh-node-<version>-linux-x86_64         the `linux-x86_64-cli` manifest artifact that the updater self-replaces
#   packaging/linux/build-cli-tarball.sh 0.2.0
set -eu

VERSION=${1:?usage: build-cli-tarball.sh <version>}
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
OUT="$ROOT/target/packaging"
NAME="rh-node-$VERSION-linux-x86_64"
STAGE="$OUT/stage/$NAME"

rm -rf "$STAGE"
mkdir -p "$STAGE"

install -m 0755 "$ROOT/target/release/rh-node" "$STAGE/rh-node"
cp "$ROOT/docs/HEADLESS.md" "$STAGE/"
install -m 0755 "$ROOT/target/release/rh-node" "$OUT/$NAME"

tar -C "$OUT/stage" -czf "$OUT/$NAME.tar.gz" "$NAME"
echo "$OUT/$NAME.tar.gz"
echo "$OUT/$NAME"
