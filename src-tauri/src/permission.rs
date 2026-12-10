//! macOS Input Monitoring permission, required to talk to a keyboard over HID.

#[cfg(target_os = "macos")]
mod imp {
    #[link(name = "IOKit", kind = "framework")]
    extern "C" {
        fn IOHIDCheckAccess(request_type: u32) -> u32;
        fn IOHIDRequestAccess(request_type: u32) -> bool;
    }

    const REQUEST_TYPE_LISTEN_EVENT: u32 = 1;
    const ACCESS_TYPE_GRANTED: u32 = 0;

    pub fn is_granted() -> bool {
        // SAFETY: plain IOKit call with a valid request type.
        unsafe { IOHIDCheckAccess(REQUEST_TYPE_LISTEN_EVENT) == ACCESS_TYPE_GRANTED }
    }

    pub fn request() -> bool {
        // SAFETY: plain IOKit call with a valid request type.
        unsafe { IOHIDRequestAccess(REQUEST_TYPE_LISTEN_EVENT) }
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    pub fn is_granted() -> bool {
        true
    }

    pub fn request() -> bool {
        true
    }
}

/// Asks for the permission if it is missing. The first time, macOS shows a
/// prompt; afterwards it only adds the app to the list in System Settings.
pub fn ensure_requested() {
    if !imp::is_granted() {
        let granted = imp::request();
        log::info!("Input Monitoring permission requested, granted: {granted}");
    }
}

/// Opens System Settings > Privacy & Security > Input Monitoring.
pub fn open_settings() {
    const URL: &str = "x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent";
    if let Err(error) = std::process::Command::new("open").arg(URL).spawn() {
        log::warn!("could not open System Settings: {error}");
    }
}
