//! Rokkit: lighting control for ROCCAT Vulcan keyboards.

mod commands;
mod error;
mod permission;
pub mod vulcan;

pub use error::Error;

use std::sync::Mutex;
use tauri_plugin_log::{Target, TargetKind};

/// The keyboard currently open, if any. Opened lazily by the commands.
#[derive(Default)]
pub(crate) struct DeviceState(pub Mutex<Option<vulcan::Vulcan>>);

pub fn run() {
    let logger = tauri_plugin_log::Builder::new()
        .level(log::LevelFilter::Info)
        .targets([
            Target::new(TargetKind::Stdout),
            Target::new(TargetKind::LogDir {
                file_name: Some("Rokkit".into()),
            }),
        ])
        .build();

    tauri::Builder::default()
        .plugin(logger)
        .manage(DeviceState::default())
        .invoke_handler(tauri::generate_handler![
            commands::device_info,
            commands::apply_lighting,
            commands::open_privacy_settings,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Rokkit");
}
