#!/bin/zsh
# Builds Rokkit, signs it with a stable local identity and installs it in /Applications.
# The stable signature keeps the macOS Input Monitoring permission across builds.
set -euo pipefail

cd "$(dirname "$0")"
[[ -f "$HOME/.cargo/env" ]] && source "$HOME/.cargo/env"

npm ci
npm run tauri build

APP="src-tauri/target/release/bundle/macos/Rokkit.app"
codesign --force --deep --sign - \
  --identifier local.rokkit.app \
  -r='designated => identifier "local.rokkit.app"' \
  "$APP"

osascript -e 'quit app "Rokkit"' 2>/dev/null || true
sleep 1
rm -rf "/Applications/Rokkit.app"
ditto "$APP" "/Applications/Rokkit.app"
open "/Applications/Rokkit.app"
echo "Rokkit installed in /Applications"
