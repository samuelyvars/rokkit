//! Minimal HID driver for ROCCAT Vulcan keyboards ("v1" protocol:
//! Vulcan TKL, Vulcan 100/120 AIMO).
//!
//! Hardware modes are sent as a single 443-byte feature report on the
//! control interface (interface 1, usage page 0x0B). The keyboard stores
//! the mode, so the app does not need to keep running.

use hidapi::{HidApi, HidDevice};
use std::{thread, time::Duration};

pub const VID: u16 = 0x1E7D;

/// Error returned when macOS denies access (Input Monitoring permission).
pub const PERMISSION_ERROR: &str = "PERMISSION";

/// macOS Input Monitoring permission.
#[cfg(target_os = "macos")]
pub mod permission {
    #[link(name = "IOKit", kind = "framework")]
    extern "C" {
        fn IOHIDCheckAccess(request: u32) -> u32;
        fn IOHIDRequestAccess(request: u32) -> bool;
    }
    const LISTEN_EVENT: u32 = 1; // kIOHIDRequestTypeListenEvent
    const GRANTED: u32 = 0; // kIOHIDAccessTypeGranted

    pub fn granted() -> bool {
        unsafe { IOHIDCheckAccess(LISTEN_EVENT) == GRANTED }
    }
    /// Shows the system prompt (or adds the app to the list in System Settings).
    pub fn request() -> bool {
        unsafe { IOHIDRequestAccess(LISTEN_EVENT) }
    }
}

/// (PID, name) of the models using this protocol.
pub const SUPPORTED: &[(u16, &str)] = &[
    (0x2FEE, "ROCCAT Vulcan TKL"),
    (0x307A, "ROCCAT Vulcan 100 AIMO"),
    (0x3098, "ROCCAT Vulcan 120 AIMO"),
];

const CTRL_USAGE_PAGE: u16 = 0x000B;
const CTRL_INTERFACE: i32 = 1;

const MODE_PACKET_LEN: usize = 443;
const COLUMN_LEN: usize = 12;

pub const MODE_STATIC: u8 = 0x01;
pub const MODE_DEFAULT: u8 = 0x02;
pub const MODE_WAVE: u8 = 0x0A;

pub const SPEED_MIN: u8 = 0x01;
pub const SPEED_MAX: u8 = 0x0B;
pub const BRIGHTNESS_MIN: u8 = 0x01;
pub const BRIGHTNESS_MAX: u8 = 0x45;

/// Highest LED id accepted (0x00..=0x5F on the TKL, more on the 100/120).
const MAX_LED_ID: u8 = 0x8F;

#[derive(Debug, Clone, serde::Serialize)]
pub struct DeviceInfo {
    pub name: String,
    pub pid: u16,
    pub firmware: String,
    /// 0 = US, 1 = DE, 2 = UK, 3 = FR, 6 = JP (as reported by the keyboard)
    pub layout: u8,
}

pub struct Vulcan {
    ctrl: HidDevice,
    pub info: DeviceInfo,
}

impl Vulcan {
    pub fn open() -> Result<Self, String> {
        let api = HidApi::new().map_err(|e| format!("hidapi: {e}"))?;
        // On macOS hidapi opens devices exclusively by default, which is denied
        // for a keyboard (and would block typing): use shared mode.
        #[cfg(target_os = "macos")]
        api.set_open_exclusive(false);

        let found = api.device_list().find(|d| {
            d.vendor_id() == VID
                && SUPPORTED.iter().any(|(pid, _)| *pid == d.product_id())
                && (d.usage_page() == CTRL_USAGE_PAGE
                    // fallback when the usage page is not reported
                    || (d.usage_page() == 0 && d.interface_number() == CTRL_INTERFACE))
        });
        let dev_info = found.ok_or("No compatible ROCCAT Vulcan keyboard found")?;

        let pid = dev_info.product_id();
        let name = SUPPORTED
            .iter()
            .find(|(p, _)| *p == pid)
            .map(|(_, n)| n.to_string())
            .unwrap_or_default();

        let ctrl = dev_info.open_device(&api).map_err(|e| {
            let e = e.to_string();
            if e.contains("not permitted") {
                PERMISSION_ERROR.to_string()
            } else {
                format!("Could not open the keyboard: {e}")
            }
        })?;

        let mut v = Vulcan {
            ctrl,
            info: DeviceInfo { name, pid, firmware: "?".into(), layout: 0 },
        };
        v.read_info();
        Ok(v)
    }

    /// Feature report 0x0F: firmware version + keyboard layout.
    fn read_info(&mut self) {
        let mut buf = [0u8; 8];
        buf[0] = 0x0F;
        if let Ok(n) = self.ctrl.get_feature_report(&mut buf) {
            let fw = buf[2];
            self.info.firmware = format!("{}.{:02}", fw / 100, fw % 100);
            if n >= 7 {
                self.info.layout = buf[6];
            }
        }
    }

    /// Waits until the keyboard reports it is ready (report 0x04, byte 1 == 1).
    fn wait_until_ready(&self) {
        let mut buf = [0u8; 3];
        for i in 0..100 {
            if i != 0 {
                thread::sleep(Duration::from_millis(25));
            }
            buf[0] = 0x04;
            if self.ctrl.get_feature_report(&mut buf).is_err() {
                continue;
            }
            if buf[1] == 0x01 {
                return;
            }
        }
    }

    /// Enables / disables "direct" mode (real-time software control).
    fn set_direct(&self, on: bool) -> Result<(), String> {
        self.ctrl
            .send_feature_report(&[0x15, 0x00, on as u8])
            .map_err(|e| format!("Sending direct mode: {e}"))
    }

    /// Sends a hardware mode. `leds` = (LED id, [r, g, b]).
    pub fn set_mode(
        &self,
        mode: u8,
        speed: u8,
        brightness: u8,
        leds: &[(u8, [u8; 3])],
    ) -> Result<(), String> {
        let buf = build_mode_packet(mode, speed, brightness, leds);
        self.ctrl
            .send_feature_report(&buf)
            .map_err(|e| format!("Sending mode: {e}"))?;
        self.wait_until_ready();
        // Make sure direct mode is off (in case OpenRGB left it on)
        self.set_direct(false)?;
        self.wait_until_ready();
        Ok(())
    }
}

pub fn build_mode_packet(
    mode: u8,
    speed: u8,
    brightness: u8,
    leds: &[(u8, [u8; 3])],
) -> [u8; MODE_PACKET_LEN] {
    let mut buf = [0u8; MODE_PACKET_LEN];
    buf[0] = 0x0D;
    buf[1] = (MODE_PACKET_LEN & 0xFF) as u8;
    buf[2] = (MODE_PACKET_LEN >> 8) as u8;
    buf[4] = mode;
    buf[5] = speed.clamp(SPEED_MIN, SPEED_MAX);
    buf[7] = brightness.clamp(BRIGHTNESS_MIN, BRIGHTNESS_MAX);

    for &(id, [r, g, b]) in leds {
        if id > MAX_LED_ID {
            continue;
        }
        let id = id as usize;
        let pos = (id / COLUMN_LEN) * COLUMN_LEN * 3 + id % COLUMN_LEN + 9;
        if pos + 2 * COLUMN_LEN < MODE_PACKET_LEN - 2 {
            buf[pos] = r;
            buf[pos + COLUMN_LEN] = g;
            buf[pos + 2 * COLUMN_LEN] = b;
        }
    }

    let sum = buf[..MODE_PACKET_LEN - 2]
        .iter()
        .fold(0u16, |acc, &x| acc.wrapping_add(x as u16));
    buf[MODE_PACKET_LEN - 2] = (sum & 0xFF) as u8;
    buf[MODE_PACKET_LEN - 1] = (sum >> 8) as u8;
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packet_header_and_checksum() {
        let p = build_mode_packet(MODE_STATIC, 6, 0x45, &[(0x02, [255, 0, 0])]);
        assert_eq!(&p[..9], &[0x0D, 0xBB, 0x01, 0x00, 0x01, 0x06, 0x00, 0x45, 0x00]);
        // Esc (id 2): column 0, row 2 -> R at 11, G at 23, B at 35
        assert_eq!(p[11], 255);
        let sum: u32 = p[..441].iter().map(|&x| x as u32).sum();
        assert_eq!(p[441] as u32 | (p[442] as u32) << 8, sum & 0xFFFF);
    }
}

#[cfg(test)]
mod hw {
    use super::*;

    /// cargo test hw_probe -- --ignored --nocapture
    #[test]
    #[ignore]
    fn hw_probe() {
        let api = HidApi::new().unwrap();
        for d in api.device_list().filter(|d| d.vendor_id() == VID) {
            println!("pid={:04x} iface={} usage_page={:04x} usage={:04x}",
                d.product_id(), d.interface_number(), d.usage_page(), d.usage());
        }
        let kb = Vulcan::open().expect("open");
        println!("{:?}", kb.info);
        // Every key cyan, for a visual check
        let leds: Vec<_> = (0..=0x5Fu8).map(|i| (i, [0, 200, 255])).collect();
        kb.set_mode(MODE_STATIC, 6, BRIGHTNESS_MAX, &leds).expect("set_mode");
        println!("OK: keyboard set to cyan");
    }
}

#[cfg(test)]
mod hw_open {
    /// cargo test hw_open_only -- --ignored --nocapture (read-only)
    #[test]
    #[ignore]
    fn hw_open_only() {
        let api = hidapi::HidApi::new().unwrap();
        for d in api.device_list().filter(|d| d.vendor_id() == super::VID) {
            println!("pid={:04x} iface={} usage_page={:04x}", d.product_id(), d.interface_number(), d.usage_page());
        }
        match super::Vulcan::open() { Ok(v) => println!("OK {:?}", v.info), Err(e) => println!("ERR {e}") }
    }
}
