<div align="center">

<img src="src-tauri/icons/icon.png" alt="Rokkit icon" width="160" />

# Rokkit

**Control the lighting of your ROCCAT Vulcan keyboard on macOS, no Swarm needed.**

[![Version](https://img.shields.io/badge/version-0.1.0-8b5cf6)](https://github.com/samuelyvars/rokkit/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-22c55e)](LICENSE)
[![macOS](https://img.shields.io/badge/macOS-11%2B-000000?logo=apple&logoColor=white)](#requirements)
[![Rust](https://img.shields.io/badge/Rust-1.92%2B-dea584?logo=rust&logoColor=white)](https://rustup.rs)
[![Tauri](https://img.shields.io/badge/Tauri-2.13-24c8db?logo=tauri&logoColor=white)](https://tauri.app)
[![Svelte](https://img.shields.io/badge/Svelte-5-ff3e00?logo=svelte&logoColor=white)](https://svelte.dev)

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

| Component | Minimum version | Notes |
| --------- | --------------- | ----- |
| macOS     | **11** Big Sur  | |
| Rust      | **1.92**        | install via [rustup](https://rustup.rs), check with `rustc --version` |
| Node.js   | **22**          | builds the interface, check with `node --version` |

Tauri 2.13 and its CLI are installed by Cargo and npm, nothing else to set up.

> [!IMPORTANT]
> Rokkit needs **Rust 1.92 or newer**. Older toolchains are rejected by Cargo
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
- **Logs:** diagnostics are written to `~/Library/Logs/local.rokkit.app/Rokkit.log`.
- **Hardware check:** `cargo run --example probe` (in `src-tauri/`) lists the keyboard's HID
  interfaces; add `-- --paint` to turn every key cyan.

## Development

```bash
npm install
npm run tauri dev     # run the app with hot reload
npm run check         # type-check the interface
cargo test --manifest-path src-tauri/Cargo.toml
```

## Project structure

```
rokkit/
├── install.sh                 # build, sign and install
├── src/                       # interface (Svelte 5 + TypeScript)
│   ├── App.svelte             # wires settings, preview and keyboard sync
│   ├── components/            # title bar, keyboard preview, control dock…
│   └── lib/
│       ├── layout.ts          # key positions, labels and zones
│       ├── settings.svelte.ts # persisted user settings
│       ├── connection.svelte.ts # connection status and writes to the keyboard
│       └── device.ts          # typed Tauri commands
└── src-tauri/                 # native app (Rust + Tauri)
    ├── src/commands.rs        # commands called by the interface
    ├── src/permission.rs      # macOS Input Monitoring permission
    ├── src/vulcan/mod.rs      # HID driver for the Vulcan keyboards
    ├── src/vulcan/protocol.rs # packet format, with unit tests
    └── examples/probe.rs      # hardware check
```

## Credits

USB protocol based on the work of the [OpenRGB](https://gitlab.com/CalcProgrammer1/OpenRGB) project.

Rokkit is an independent project, not affiliated with ROCCAT or Turtle Beach.

## License

Released under the [MIT License](LICENSE).
