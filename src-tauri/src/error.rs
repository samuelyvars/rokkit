use serde::{Serialize, Serializer};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// macOS denied access to the keyboard (Input Monitoring permission).
    #[error("Input Monitoring permission is required")]
    PermissionDenied,
    #[error("No compatible ROCCAT Vulcan keyboard found")]
    NotFound,
    #[error("Keyboard communication failed: {0}")]
    Hid(#[from] hidapi::HidError),
}

pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Sent to the front-end as `{ kind, message }`.
impl Serialize for Error {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct Payload<'a> {
            kind: &'a str,
            message: String,
        }
        let kind = match self {
            Error::PermissionDenied => "permission",
            Error::NotFound => "notFound",
            Error::Hid(_) => "hid",
        };
        Payload {
            kind,
            message: self.to_string(),
        }
        .serialize(serializer)
    }
}
