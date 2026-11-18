# vulcan-light

A small macOS app (Rust + Tauri) to control the lighting of a **ROCCAT Vulcan TKL**
keyboard (also Vulcan 100 / 120 AIMO), without the Swarm software.

- Modes: static (per-key colors), rainbow wave, ROCCAT default, off
- Brightness and speed
- Settings are saved to the keyboard

## Install

Requirements: [Rust](https://rustup.rs) and `cargo install tauri-cli --version "^2"`.

```bash
./install.sh
```

The app is installed in `/Applications`. On first launch, allow **Vulcan Light** in
System Settings → Privacy & Security → Input Monitoring, then relaunch the app.

USB protocol based on the work of the [OpenRGB](https://gitlab.com/CalcProgrammer1/OpenRGB) project.
