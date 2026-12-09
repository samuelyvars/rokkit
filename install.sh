#!/bin/zsh
# Builds Rokkit, signs it with a stable identity and installs it in /Applications.
# The stable signature keeps the macOS Input Monitoring permission across builds.
set -e
source "$HOME/.cargo/env"
cd "$(dirname "$0")/src-tauri"
cargo tauri build
APP="target/release/bundle/macos/Rokkit.app"
codesign --force --deep --sign - \
  --identifier local.rokkit.app \
  -r='designated => identifier "local.rokkit.app"' \
  "$APP"
osascript -e 'quit app "Rokkit"' 2>/dev/null || true
osascript -e 'quit app "Vulcan Light"' 2>/dev/null || true
sleep 1
rm -rf "/Applications/Rokkit.app" "/Applications/Vulcan Light.app"
ditto "$APP" "/Applications/Rokkit.app"
open "/Applications/Rokkit.app"
echo "Rokkit installed in /Applications"
