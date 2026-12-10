<div align="center">

<img src="src-tauri/icons/icon.png" alt="Rokkit icon" width="160" />

# Rokkit

**Control the lighting of your ROCCAT Vulcan keyboard on macOS, no Swarm needed.**

[![Version](https://img.shields.io/badge/version-0.1.0-8b5cf6)](https://github.com/samuelyvars/rokkit/releases)
[![macOS](https://img.shields.io/badge/macOS-11%2B-000000?logo=apple&logoColor=white)](#requirements)
[![Rust](https://img.shields.io/badge/Rust-1.90%2B-dea584?logo=rust&logoColor=white)](https://rustup.rs)
[![Tauri](https://img.shields.io/badge/Tauri-2.12-24c8db?logo=tauri&logoColor=white)](https://tauri.app)

</div>

<p align="center">
  <img src="docs/screenshots/static.png" alt="Rokkit in Static mode, with per-key colors" width="49%" />
  <img src="docs/screenshots/wave.png" alt="Rokkit in Rainbow wave mode" width="49%" />
</p>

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

| Component  | Minimum version | Notes |
| ---------- | --------------- | ----- |
| macOS      | **11** Big Sur | |
| Rust       | **1.90** | install via [rustup](https://rustup.rs), check with `rustc --version` |
| Tauri      | **2.12** | the app is built on Tauri 2.12 (pinned in `Cargo.lock`) |
| Tauri CLI  | **2.12** | `cargo install tauri-cli --version "^2.12"` |

> [!IMPORTANT]
> Rokkit needs **Rust 1.90 or newer**. Older toolchains are rejected by Cargo
> (`rust-version` is set in `Cargo.toml`). Run `rustup update` if needed.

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
