//! Commands invoked by the front-end.

use crate::error::Result;
use crate::vulcan::{protocol::HardwareMode, DeviceInfo, Led, Vulcan};
use crate::{permission, DeviceState};
use serde::Deserialize;
use tauri::State;

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LightingMode {
    Static,
    Wave,
    Default,
    Off,
}

#[derive(Debug, Deserialize)]
pub struct LightingRequest {
    mode: LightingMode,
    /// Effect speed, 1..=11.
    speed: u8,
    /// Brightness in percent, 0..=100.
    brightness: u8,
    /// Per-key colors for the static mode, as `[LED id, r, g, b]`.
    leds: Vec<(u8, u8, u8, u8)>,
}

/// Connects to the keyboard and returns its details.
#[tauri::command]
pub fn device_info(state: State<DeviceState>) -> Result<DeviceInfo> {
    permission::ensure_requested();
    let mut device = state
        .0
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    *device = None;
    let keyboard = Vulcan::open().inspect_err(|error| log::warn!("connection failed: {error}"))?;
    log::info!("connected to {:?}", keyboard.info);
    let info = keyboard.info.clone();
    *device = Some(keyboard);
    Ok(info)
}

/// Writes a lighting mode to the keyboard, which keeps it in memory.
#[tauri::command]
pub fn apply_lighting(state: State<DeviceState>, request: LightingRequest) -> Result<()> {
    let leds: Vec<Led> = request
        .leds
        .iter()
        .map(|&(id, r, g, b)| Led { id, rgb: [r, g, b] })
        .collect();

    let (mode, leds) = match request.mode {
        LightingMode::Static => (HardwareMode::Static, leds.as_slice()),
        LightingMode::Wave => (HardwareMode::Wave, &[][..]),
        LightingMode::Default => (HardwareMode::Default, &[][..]),
        // The keyboard has no "off" mode: use static with every LED black.
        LightingMode::Off => (HardwareMode::Static, &[][..]),
    };

    with_keyboard(&state, |keyboard| {
        keyboard.set_mode(mode, request.speed, request.brightness, leds)
    })
    .inspect_err(|error| log::warn!("apply failed: {error}"))
}

#[tauri::command]
pub fn open_privacy_settings() {
    permission::open_settings();
}

/// Runs `action` on the open keyboard. The keyboard is (re)opened when needed,
/// and the action is retried once in case it was unplugged and plugged back.
fn with_keyboard<T>(state: &DeviceState, action: impl Fn(&Vulcan) -> Result<T>) -> Result<T> {
    let mut device = state
        .0
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(keyboard) = device.as_ref() {
        if let Ok(value) = action(keyboard) {
            return Ok(value);
        }
    }
    let keyboard = device.insert(Vulcan::open()?);
    action(keyboard)
}
