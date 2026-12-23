#![forbid(unsafe_code)]

pub mod desktop;
pub mod evidence;
pub mod history;
pub mod host;
pub mod preferences;
pub mod resources;

/// No guest-management service is shipped in this preview.
pub const STATUS: &str = "unavailable";

/// No message state has been independently verified in this build.
pub const MESSAGING_STATUS: &str = "unknown";
