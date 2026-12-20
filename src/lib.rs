#![forbid(unsafe_code)]

pub mod evidence;
pub mod host;

/// No guest-management service is shipped in this preview.
pub const STATUS: &str = "unavailable";
