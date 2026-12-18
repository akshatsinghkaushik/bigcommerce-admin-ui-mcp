#!/bin/sh
# Point git at the tracked hooks directory.
set -eu
cd "$(dirname "$0")/.."
git config core.hooksPath .githooks
echo "hooks: core.hooksPath=.githooks"
