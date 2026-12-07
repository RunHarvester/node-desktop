#!/usr/bin/env python3
"""Writes manifest.json for a release (docs/ARCHITECTURE.md, "Updates").

  make-manifest.py --version 0.2.0 --min-supported 0.1.0 --rollout 10 \
      --base-url https://runharvester.com/node/releases/0.2.0 \
      --artifact windows-x86_64=target/packaging/RunHarvester-Node-0.2.0-windows-x86_64.exe \
      --artifact linux-x86_64-appimage=target/packaging/RunHarvester_Node-0.2.0-x86_64.AppImage \
      --artifact linux-x86_64-cli=target/packaging/rh-node-0.2.0-linux-x86_64 \
      --artifact macos-universal=target/packaging/RunHarvester-Node-0.2.0-macos-universal.zip \
      --artifact esp32s3-tdisplay=target/packaging/rh-esp32s3-0.2.0.bin \
      [--previous manifest.json] [--expires-in-days 30] --out manifest.json

Sign the result afterwards with `rh-node-release sign manifest.json`; any later byte change invalidates it.
The manifest carries `expires_at` (default: now + 30 days); nodes refuse it afterwards, so re-run and re-sign before
then even when nothing changed.
"""
import argparse
import datetime
import hashlib
import json
import os

PLATFORMS = (
    "windows-x86_64",
    "windows-aarch64",
    "linux-x86_64-appimage",
    "linux-x86_64-cli",
    "linux-x86_64-min-cli",
    "linux-aarch64-cli",
    "linux-armv7hf-cli",
    "linux-armv6hf-cli",
    "linux-mips-cli",
    "linux-mipsel-cli",
    "macos-universal",
    "esp32s3-tdisplay",
)
READ_BLOCK = 1 << 20
DEFAULT_EXPIRES_IN_DAYS = 30
TIMESTAMP_FORMAT = "%Y-%m-%dT%H:%M:%SZ"


def sha256(path):
    digest = hashlib.sha256()
    with open(path, "rb") as file:
        for block in iter(lambda: file.read(READ_BLOCK), b""):
            digest.update(block)
    return digest.hexdigest()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--version", required=True)
    parser.add_argument("--min-supported", required=True)
    parser.add_argument("--rollout", type=int, default=100, help="percent of nodes, 0..100")
    parser.add_argument("--base-url", required=True, help="where the artifacts are uploaded")
    parser.add_argument("--notes-url")
    parser.add_argument("--artifact", action="append", default=[], metavar="PLATFORM=PATH")
    parser.add_argument("--previous", help="earlier manifest whose other releases are kept")
    parser.add_argument("--expires-in-days", type=int, default=DEFAULT_EXPIRES_IN_DAYS,
                        help="days until nodes stop trusting this manifest (default %d)" % DEFAULT_EXPIRES_IN_DAYS)
    parser.add_argument("--out", required=True)
    args = parser.parse_args()

    if not 0 <= args.rollout <= 100:
        parser.error("--rollout must be 0..100")
    if args.expires_in_days < 1:
        parser.error("--expires-in-days must be at least 1")

    now = datetime.datetime.now(datetime.timezone.utc)

    artifacts = {}
    for item in args.artifact:
        platform, _, path = item.partition("=")
        if platform not in PLATFORMS:
            parser.error("unknown platform %s; expected one of %s" % (platform, ", ".join(PLATFORMS)))
        artifacts[platform] = {
            "url": "%s/%s" % (args.base_url.rstrip("/"), os.path.basename(path)),
            "sha256": sha256(path),
            "size": os.path.getsize(path),
        }

    releases = []
    if args.previous:
        with open(args.previous, encoding="utf-8") as file:
            releases = [r for r in json.load(file)["releases"] if r["version"] != args.version]

    release = {
        "version": args.version,
        "published_at": now.strftime(TIMESTAMP_FORMAT),
        "artifacts": artifacts,
    }
    if args.notes_url:
        release["notes_url"] = args.notes_url

    manifest = {
        "schema": 1,
        "available": True,
        "latest": args.version,
        "min_supported": args.min_supported,
        "rollout_percent": args.rollout,
        "releases": [release] + releases,
        "expires_at": (now + datetime.timedelta(days=args.expires_in_days)).strftime(TIMESTAMP_FORMAT),
    }

    with open(args.out, "w", encoding="utf-8", newline="\n") as file:
        json.dump(manifest, file, indent=2)
        file.write("\n")


if __name__ == "__main__":
    main()
