//! Packet format of the ROCCAT Vulcan "v1" HID protocol.
//!
//! Based on the protocol documented by the OpenRGB project.

/// Feature report that sets a hardware lighting mode.
pub const MODE_REPORT_ID: u8 = 0x0D;
/// Feature report that returns the firmware version and key layout.
pub const INFO_REPORT_ID: u8 = 0x0F;
/// Feature report whose second byte is 1 once the keyboard is ready.
pub const READY_REPORT_ID: u8 = 0x04;
/// Feature report that toggles direct (software driven) control.
pub const DIRECT_MODE_REPORT_ID: u8 = 0x15;

pub const MODE_PACKET_LEN: usize = 443;

/// LED colors are stored by columns of 12 LEDs: 12 red, 12 green, 12 blue bytes.
const LEDS_PER_COLUMN: usize = 12;
const LED_DATA_OFFSET: usize = 9;
const CHECKSUM_LEN: usize = 2;
/// Highest LED id (0x00..=0x5F on the TKL, more on the 100/120).
const MAX_LED_ID: u8 = 0x8F;

pub const SPEED_MIN: u8 = 0x01;
pub const SPEED_MAX: u8 = 0x0B;
pub const BRIGHTNESS_MIN: u8 = 0x01;
pub const BRIGHTNESS_MAX: u8 = 0x45;

/// Lighting modes stored by the keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum HardwareMode {
    Static = 0x01,
    /// The ROCCAT "AIMO" effect the keyboard ships with.
    Default = 0x02,
    Wave = 0x0A,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Led {
    pub id: u8,
    pub rgb: [u8; 3],
}

/// Maps a brightness in percent to the keyboard range. Never returns 0, which
/// the keyboard does not accept.
pub fn brightness_from_percent(percent: u8) -> u8 {
    let percent = u32::from(percent.min(100));
    let level = (percent * u32::from(BRIGHTNESS_MAX) + 50) / 100;
    (level as u8).max(BRIGHTNESS_MIN)
}

/// Builds the mode packet. LEDs not listed stay off.
pub fn mode_packet(
    mode: HardwareMode,
    speed: u8,
    brightness: u8,
    leds: &[Led],
) -> [u8; MODE_PACKET_LEN] {
    let mut packet = [0u8; MODE_PACKET_LEN];
    let [len_low, len_high] = (MODE_PACKET_LEN as u16).to_le_bytes();
    packet[0] = MODE_REPORT_ID;
    packet[1] = len_low;
    packet[2] = len_high;
    packet[4] = mode as u8;
    packet[5] = speed.clamp(SPEED_MIN, SPEED_MAX);
    packet[7] = brightness.clamp(BRIGHTNESS_MIN, BRIGHTNESS_MAX);

    let data_end = MODE_PACKET_LEN - CHECKSUM_LEN;
    for led in leds.iter().filter(|led| led.id <= MAX_LED_ID) {
        let id = usize::from(led.id);
        let red =
            (id / LEDS_PER_COLUMN) * LEDS_PER_COLUMN * 3 + id % LEDS_PER_COLUMN + LED_DATA_OFFSET;
        let blue = red + 2 * LEDS_PER_COLUMN;
        if blue < data_end {
            packet[red] = led.rgb[0];
            packet[red + LEDS_PER_COLUMN] = led.rgb[1];
            packet[blue] = led.rgb[2];
        }
    }

    let checksum = packet[..data_end]
        .iter()
        .fold(0u16, |sum, &byte| sum.wrapping_add(u16::from(byte)));
    packet[data_end..].copy_from_slice(&checksum.to_le_bytes());
    packet
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header() {
        let packet = mode_packet(HardwareMode::Static, 6, BRIGHTNESS_MAX, &[]);
        assert_eq!(
            &packet[..9],
            &[0x0D, 0xBB, 0x01, 0x00, 0x01, 0x06, 0x00, 0x45, 0x00]
        );
    }

    #[test]
    fn led_colors_are_stored_by_column() {
        // Esc (id 2) is in the first column: red at 9 + 2, then +12 for green and blue.
        let packet = mode_packet(
            HardwareMode::Static,
            6,
            1,
            &[Led {
                id: 2,
                rgb: [10, 20, 30],
            }],
        );
        assert_eq!((packet[11], packet[23], packet[35]), (10, 20, 30));
    }

    #[test]
    fn checksum_is_the_sum_of_the_data() {
        let packet = mode_packet(
            HardwareMode::Static,
            6,
            1,
            &[Led {
                id: 2,
                rgb: [255, 0, 0],
            }],
        );
        let sum: u32 = packet[..441].iter().map(|&byte| u32::from(byte)).sum();
        assert_eq!(u16::from_le_bytes([packet[441], packet[442]]), sum as u16);
    }

    #[test]
    fn out_of_range_values_are_clamped() {
        let packet = mode_packet(
            HardwareMode::Wave,
            0,
            0xFF,
            &[Led {
                id: 0xFF,
                rgb: [1, 1, 1],
            }],
        );
        assert_eq!((packet[5], packet[7]), (SPEED_MIN, BRIGHTNESS_MAX));
    }

    #[test]
    fn brightness_conversion() {
        assert_eq!(brightness_from_percent(0), BRIGHTNESS_MIN);
        assert_eq!(brightness_from_percent(100), BRIGHTNESS_MAX);
        assert_eq!(brightness_from_percent(250), BRIGHTNESS_MAX);
    }
}
