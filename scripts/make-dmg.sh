#!/usr/bin/env bash
# Pack dist/Chime Clock.app into dist/Chime-Clock-<version>-<arch>.dmg with an Applications shortcut.
# Run scripts/bundle-macos.sh first.
set -euo pipefail

cd "$(dirname "$0")/.."
NAME="Chime Clock"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
ARCH="$(uname -m)"
APP="dist/$NAME.app"
DMG="dist/Chime-Clock-$VERSION-$ARCH.dmg"

if [[ ! -d "$APP" ]]; then
  echo "Missing $APP, run scripts/bundle-macos.sh first" >&2
  exit 1
fi

STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT

cp -R "$APP" "$STAGE/"
ln -s /Applications "$STAGE/Applications"
rm -f "$DMG"
hdiutil create -volname "$NAME" -srcfolder "$STAGE" -ov -format UDZO "$DMG" >/dev/null

echo "Built $DMG"
