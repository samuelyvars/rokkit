//! Lists ROCCAT HID interfaces and, with `--paint`, turns every key cyan.
//!
//! cargo run --example probe [-- --paint]

use rokkit_lib::vulcan::{protocol::HardwareMode, Led, Vulcan, VENDOR_ID};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api = hidapi::HidApi::new()?;
    for device in api
        .device_list()
        .filter(|device| device.vendor_id() == VENDOR_ID)
    {
        println!(
            "pid={:04x} interface={} usage_page={:04x} usage={:04x}",
            device.product_id(),
            device.interface_number(),
            device.usage_page(),
            device.usage(),
        );
    }

    let keyboard = Vulcan::open()?;
    println!("{:?}", keyboard.info);

    if std::env::args().any(|arg| arg == "--paint") {
        let leds: Vec<Led> = (0..=0x5F)
            .map(|id| Led {
                id,
                rgb: [0, 200, 255],
            })
            .collect();
        keyboard.set_mode(HardwareMode::Static, 6, 100, &leds)?;
        println!("Every key set to cyan");
    }
    Ok(())
}
