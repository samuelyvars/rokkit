//! HID driver for ROCCAT Vulcan keyboards using the "v1" protocol
//! (Vulcan TKL, Vulcan 100 AIMO and Vulcan 120 AIMO).
//!
//! Lighting modes are written as a single feature report on the control
//! interface. The keyboard stores the mode, so the app does not need to keep
//! running.

pub mod protocol;

use crate::error::{Error, Result};
use hidapi::{HidApi, HidDevice};
use protocol::{HardwareMode, DIRECT_MODE_REPORT_ID, INFO_REPORT_ID, READY_REPORT_ID};
use serde::Serialize;
use std::{thread, time::Duration};

pub use protocol::Led;

pub const VENDOR_ID: u16 = 0x1E7D;

/// Models using this protocol, by product id.
pub const SUPPORTED_MODELS: &[(u16, &str)] = &[
    (0x2FEE, "ROCCAT Vulcan TKL"),
    (0x307A, "ROCCAT Vulcan 100 AIMO"),
    (0x3098, "ROCCAT Vulcan 120 AIMO"),
];

const CONTROL_USAGE_PAGE: u16 = 0x000B;
const CONTROL_INTERFACE: i32 = 1;

const READY_POLL_INTERVAL: Duration = Duration::from_millis(25);
const READY_POLL_ATTEMPTS: u32 = 100;

#[derive(Debug, Clone, Serialize)]
pub struct DeviceInfo {
    pub name: String,
    pub pid: u16,
    pub firmware: String,
    /// Key layout reported by the keyboard: 0 = US, 1 = DE, 2 = UK, 3 = FR, 6 = JP.
    pub layout: u8,
}

pub struct Vulcan {
    control: HidDevice,
    pub info: DeviceInfo,
}

impl Vulcan {
    /// Opens the first supported keyboard found.
    pub fn open() -> Result<Self> {
        let api = HidApi::new()?;
        // On macOS hidapi opens devices exclusively by default. That is denied
        // for keyboards and would block typing, so use shared access.
        #[cfg(target_os = "macos")]
        api.set_open_exclusive(false);

        let device = api
            .device_list()
            .find(|device| {
                device.vendor_id() == VENDOR_ID
                    && model_name(device.product_id()).is_some()
                    && (device.usage_page() == CONTROL_USAGE_PAGE
                        // Some systems do not report the usage page.
                        || (device.usage_page() == 0 && device.interface_number() == CONTROL_INTERFACE))
            })
            .ok_or(Error::NotFound)?;

        let control = device.open_device(&api).map_err(|error| {
            if error.to_string().contains("not permitted") {
                Error::PermissionDenied
            } else {
                Error::Hid(error)
            }
        })?;

        let pid = device.product_id();
        let mut keyboard = Vulcan {
            control,
            info: DeviceInfo {
                name: model_name(pid).unwrap_or_default().to_owned(),
                pid,
                firmware: "unknown".to_owned(),
                layout: 0,
            },
        };
        keyboard.read_info();
        Ok(keyboard)
    }

    /// Writes a lighting mode. `brightness` is in percent; LEDs not listed stay off.
    pub fn set_mode(
        &self,
        mode: HardwareMode,
        speed: u8,
        brightness: u8,
        leds: &[Led],
    ) -> Result<()> {
        let brightness = protocol::brightness_from_percent(brightness);
        self.control
            .send_feature_report(&protocol::mode_packet(mode, speed, brightness, leds))?;
        self.wait_until_ready();
        // Direct mode overrides the stored mode: make sure another tool
        // (such as OpenRGB) did not leave it on.
        self.control
            .send_feature_report(&[DIRECT_MODE_REPORT_ID, 0x00, 0x00])?;
        self.wait_until_ready();
        Ok(())
    }

    /// Reads the firmware version and key layout. Failures are not fatal.
    fn read_info(&mut self) {
        let mut report = [0u8; 8];
        report[0] = INFO_REPORT_ID;
        match self.control.get_feature_report(&mut report) {
            Ok(len) => {
                let version = report[2];
                self.info.firmware = format!("{}.{:02}", version / 100, version % 100);
                if len >= 7 {
                    self.info.layout = report[6];
                }
            }
            Err(error) => log::warn!("could not read keyboard info: {error}"),
        }
    }

    /// Waits until the keyboard has processed the last report.
    fn wait_until_ready(&self) {
        for attempt in 0..READY_POLL_ATTEMPTS {
            if attempt > 0 {
                thread::sleep(READY_POLL_INTERVAL);
            }
            let mut report = [READY_REPORT_ID, 0, 0];
            if self.control.get_feature_report(&mut report).is_ok() && report[1] == 0x01 {
                return;
            }
        }
        log::warn!("keyboard did not report ready in time");
    }
}

fn model_name(pid: u16) -> Option<&'static str> {
    SUPPORTED_MODELS
        .iter()
        .find(|(model_pid, _)| *model_pid == pid)
        .map(|(_, name)| *name)
}
