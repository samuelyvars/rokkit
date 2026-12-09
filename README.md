<div align="center">

<img src="src-tauri/icons/icon.png" alt="Rokkit icon" width="160" />

# Rokkit

**Control the lighting of your ROCCAT Vulcan keyboard on macOS — no Swarm needed.**

[![Version](https://img.shields.io/badge/version-0.1.0-8b5cf6)](https://github.com/samuelyvars/rokkit/releases)
[![macOS](https://img.shields.io/badge/macOS-11%2B-000000?logo=apple&logoColor=white)](#requirements)
[![Rust](https://img.shields.io/badge/Rust-stable-dea584?logo=rust&logoColor=white)](https://rustup.rs)
[![Tauri](https://img.shields.io/badge/Tauri-2-24c8db?logo=tauri&logoColor=white)](https://tauri.app)

</div>

---

## Features

- 🎨 **Static mode** with per-key colors
- 🌈 **Rainbow wave** animation
- ⚡ **ROCCAT default** effect, or **off**
- 🔆 Adjustable **brightness** and **speed**
- 💾 Settings are **saved to the keyboard**, so they persist without the app running
- 🪶 Lightweight native app (~7 MB), built with Rust + Tauri

## Supported keyboards

| Keyboard              | Status |
| --------------------- | ------ |
| ROCCAT Vulcan TKL     | ✅ Tested |
| ROCCAT Vulcan 100 AIMO | ☑️ Should work |
| ROCCAT Vulcan 120 AIMO | ☑️ Should work |

## Requirements

| Component  | Version |
| ---------- | ------- |
| macOS      | 11 Big Sur or later |
| Rust       | stable, via [rustup](https://rustup.rs) |
| Tauri CLI  | 2.x — `cargo install tauri-cli --version "^2"` |

## Install

```bash
git clone https://github.com/samuelyvars/rokkit.git
cd rokkit
./install.sh
```

The script builds the app, signs it with a stable local identity and installs it in
`/Applications/Rokkit.app`.

### First launch

macOS needs permission to talk to the keyboard over USB:

1. Open **System Settings → Privacy & Security → Input Monitoring**
2. Enable **Rokkit**
3. Relaunch the app

The stable signature keeps this permission across rebuilds.

## Troubleshooting

- **The keyboard does not react:** check the Input Monitoring permission above, then unplug
  and replug the keyboard.
- **Logs:** diagnostics are written to `~/Library/Logs/Rokkit.log`.

## Project structure

```
rokkit/
├── install.sh          # build, sign and install
├── ui/index.html       # interface
└── src-tauri/
    ├── src/main.rs     # Tauri app and commands
    └── src/vulcan.rs   # USB HID protocol for the Vulcan keyboards
```

## Credits

USB protocol based on the work of the [OpenRGB](https://gitlab.com/CalcProgrammer1/OpenRGB) project.

Rokkit is an independent project, not affiliated with ROCCAT or Turtle Beach.
