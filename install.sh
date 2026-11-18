#!/bin/zsh
# Builds Vulcan Light, signs it with a stable identity and installs it in /Applications.
# The stable signature keeps the macOS Input Monitoring permission across builds.
set -e
source "$HOME/.cargo/env"
cd "$(dirname "$0")/src-tauri"
cargo tauri build
APP="target/release/bundle/macos/Vulcan Light.app"
codesign --force --deep --sign - \
  --identifier local.vulcanlight.app \
  -r='designated => identifier "local.vulcanlight.app"' \
  "$APP"
osascript -e 'quit app "Vulcan Light"' 2>/dev/null || true
sleep 1
rm -rf "/Applications/Vulcan Light.app"
ditto "$APP" "/Applications/Vulcan Light.app"
open "/Applications/Vulcan Light.app"
echo "Vulcan Light installed in /Applications"
