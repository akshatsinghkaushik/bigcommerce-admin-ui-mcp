#!/bin/sh
# Build the macOS app, signing and notarizing when this machine has a
# Developer ID. Without one the build is unsigned and says so: Apple and
# Windows both warn about an unsigned download, and that is honest.
set -eu
cd "$(dirname "$0")/.."

identity=$(security find-identity -v -p codesigning 2>/dev/null | grep -o '"Developer ID Application: [^"]*"' | head -1 | tr -d '"' || true)
if [ -n "$identity" ]; then
  export APPLE_SIGNING_IDENTITY="$identity"
  echo "signing as $identity"
  if [ -n "${APPLE_ID:-}" ] && [ -n "${APPLE_PASSWORD:-}" ] && [ -n "${APPLE_TEAM_ID:-}" ]; then
    export APPLE_NOTARIZE=true
    echo "notarizing"
  else
    echo "no APPLE_ID / APPLE_PASSWORD / APPLE_TEAM_ID: signed, not notarized"
  fi
else
  echo "no Developer ID on this machine: building unsigned"
fi

cargo build --release
npm run tauri build
