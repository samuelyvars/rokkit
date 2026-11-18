// Prevents an extra console window on Windows in release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod vulcan;

use serde::Deserialize;
use std::sync::Mutex;
use tauri::State;
use vulcan::{DeviceInfo, Vulcan};

/// Appends a line to ~/Library/Logs/Vulcan Light.log (diagnostics).
fn log(msg: &str) {
    use std::io::Write;
    if let Some(home) = std::env::var_os("HOME") {
        let path = std::path::Path::new(&home).join("Library/Logs/Vulcan Light.log");
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let t = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let _ = writeln!(f, "[{t}] {msg}");
        }
    }
}

#[derive(Default)]
struct AppState(Mutex<Option<Vulcan>>);

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Mode {
    Static,
    Wave,
    Default,
    Off,
}

#[derive(Deserialize)]
struct ApplyRequest {
    mode: Mode,
    /// 1..=11
    speed: u8,
    /// 0..=100 (%)
    brightness: u8,
    /// [LED id, r, g, b]
    leds: Vec<(u8, u8, u8, u8)>,
}

/// Runs `f` on the open keyboard, (re)opening it when needed.
fn with_device<T>(
    state: &State<AppState>,
    f: impl Fn(&Vulcan) -> Result<T, String>,
) -> Result<T, String> {
    let mut guard = state.0.lock().map_err(|_| "poisoned lock")?;
    if guard.is_none() {
        *guard = Some(Vulcan::open()?);
    }
    match f(guard.as_ref().unwrap()) {
        Ok(v) => Ok(v),
        Err(_) => {
            // The keyboard may have been unplugged/replugged: retry once.
            *guard = Some(Vulcan::open()?);
            f(guard.as_ref().unwrap())
        }
    }
}

#[tauri::command]
fn device_info(state: State<AppState>) -> Result<DeviceInfo, String> {
    let mut guard = state.0.lock().map_err(|_| "poisoned lock")?;
    #[cfg(target_os = "macos")]
    if !vulcan::permission::granted() {
        let ok = vulcan::permission::request();
        log(&format!("Input Monitoring permission requested: {ok}"));
    }
    match Vulcan::open() {
        Ok(v) => {
            log(&format!("connected: {:?}", v.info));
            let info = v.info.clone();
            *guard = Some(v);
            Ok(info)
        }
        Err(e) => {
            log(&format!("connection failed: {e}"));
            *guard = None;
            Err(e)
        }
    }
}

#[tauri::command]
fn apply(state: State<AppState>, req: ApplyRequest) -> Result<(), String> {
    let brightness = ((req.brightness.min(100) as u32 * vulcan::BRIGHTNESS_MAX as u32 + 50)
        / 100)
        .max(1) as u8;
    let leds: Vec<(u8, [u8; 3])> = req.leds.iter().map(|&(id, r, g, b)| (id, [r, g, b])).collect();

    let res = with_device(&state, |kb| match req.mode {
        Mode::Static => kb.set_mode(vulcan::MODE_STATIC, req.speed, brightness, &leds),
        Mode::Wave => kb.set_mode(vulcan::MODE_WAVE, req.speed, brightness, &[]),
        Mode::Default => kb.set_mode(vulcan::MODE_DEFAULT, req.speed, brightness, &[]),
        // "Off" = static mode with every LED at zero.
        Mode::Off => kb.set_mode(vulcan::MODE_STATIC, req.speed, brightness, &[]),
    });
    if let Err(e) = &res {
        log(&format!("apply failed: {e}"));
    }
    res
}

/// Opens System Settings > Privacy & Security > Input Monitoring.
#[tauri::command]
fn open_privacy_settings() {
    let _ = std::process::Command::new("open")
        .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent")
        .spawn();
}

fn main() {
    tauri::Builder::default()
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![device_info, apply, open_privacy_settings])
        .run(tauri::generate_context!())
        .expect("error while running the application");
}
