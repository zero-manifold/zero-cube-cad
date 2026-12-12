#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
LOCK_FILE="$ROOT_DIR/CORE_LOCK.toml"
BIN_DIR="$ROOT_DIR/bin"

if [ ! -f "$LOCK_FILE" ]; then
  echo "Error: CORE_LOCK.toml not found at $LOCK_FILE" >&2
  exit 1
fi

CORE_VERSION=$(sed -nE 's/^core_version\s*=\s*"([^"]*)".*/\1/p' "$LOCK_FILE" | head -n 1)
EXPECTED_SHA=$(sed -nE 's/^linux_x86_64_sha256\s*=\s*"([^"]*)".*/\1/p' "$LOCK_FILE" | head -n 1)

if [ -z "$CORE_VERSION" ] || [ "$CORE_VERSION" = "v0.0.0" ] || [ "$CORE_VERSION" = "nightly" ]; then
  URL="https://github.com/zero-manifold/zero-cube-core/releases/download/nightly/zero-cube-core-nightly-linux-x86_64.tar.gz"
  TAG_LABEL="nightly"
else
  URL="https://github.com/zero-manifold/zero-cube-core/releases/download/${CORE_VERSION}/zero-cube-core-linux-x86_64.tar.gz"
  TAG_LABEL="$CORE_VERSION"
fi

mkdir -p "$BIN_DIR"
TMP_ARCHIVE=$(mktemp /tmp/zero-cube-core.XXXXXX.tar.gz)
trap 'rm -f "$TMP_ARCHIVE"' EXIT

echo "Downloading zc-server ($TAG_LABEL) from $URL..."
curl -fsSL "$URL" -o "$TMP_ARCHIVE"

if [ -n "$EXPECTED_SHA" ] && [ "$TAG_LABEL" != "nightly" ]; then
  ACTUAL_SHA=$(sha256sum "$TMP_ARCHIVE" | awk '{print $1}')
  if [ "$ACTUAL_SHA" != "$EXPECTED_SHA" ]; then
    echo "SHA256 mismatch! Expected $EXPECTED_SHA, got $ACTUAL_SHA" >&2
    exit 1
  fi
  echo "SHA256 verified: $ACTUAL_SHA"
fi

tar -xzf "$TMP_ARCHIVE" -C "$BIN_DIR"
chmod +x "$BIN_DIR/zc-server"
echo "Installed $BIN_DIR/zc-server ($TAG_LABEL)"
