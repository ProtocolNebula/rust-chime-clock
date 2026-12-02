#!/usr/bin/env bash
# Build, package and publish a GitHub release from this Mac with the gh CLI.
# Tag is taken from Cargo.toml (v<version>). Re-running replaces the DMG on an existing release.
# Requires: gh (authenticated), clean git tree, HEAD pushed to origin.
set -euo pipefail

cd "$(dirname "$0")/.."

if ! command -v gh >/dev/null 2>&1; then
  echo "gh CLI not found. Install with: brew install gh && gh auth login" >&2
  exit 1
fi

if [[ -n "$(git status --porcelain)" ]]; then
  echo "Working tree not clean. Commit or stash changes first." >&2
  exit 1
fi

git fetch --quiet origin
if [[ -z "$(git branch -r --contains HEAD)" ]]; then
  echo "HEAD is not on origin. Push first: git push" >&2
  exit 1
fi

VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
TAG="v$VERSION"
SHA="$(git rev-parse HEAD)"
DMG="dist/Chime-Clock-$VERSION-$(uname -m).dmg"

cargo test
scripts/bundle-macos.sh
scripts/make-dmg.sh

if gh release view "$TAG" >/dev/null 2>&1; then
  echo "Release $TAG exists, replacing asset"
  gh release upload "$TAG" "$DMG" --clobber
else
  gh release create "$TAG" "$DMG" \
    --target "$SHA" \
    --title "Chime Clock $TAG" \
    --generate-notes
fi

echo "Published $TAG"
