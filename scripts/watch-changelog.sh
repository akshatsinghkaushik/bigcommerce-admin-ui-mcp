#!/bin/sh
# Weekly check for new entries on the public BigCommerce changelog.
# Installed as com.akshat.bigcommerce-changelog by scripts/install-changelog-job.sh.
set -u
BIN="${BC_BIN:-$HOME/.local/bin/bigcommerce-admin-ui-mcp}"
REPO="${BC_REPO:-$HOME/Code/bigcommerce-admin-ui-mcp}"
LOG="$HOME/Library/Logs/bigcommerce-changelog.log"
mkdir -p "$(dirname "$LOG")"
[ -x "$BIN" ] || { echo "$(date -u +%FT%TZ) $BIN not found" >>"$LOG"; exit 0; }
echo "== $(date -u +%FT%TZ) ==" >>"$LOG"
"$BIN" changelog --out "$REPO/docs" >>"$LOG" 2>&1
echo >>"$LOG"
