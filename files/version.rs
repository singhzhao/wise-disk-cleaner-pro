//! Static build info for Wise Disk Cleaner Pro.

pub const BUILD_VERSION: &str  = "v4.3.3";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "0b53039fef4e";
pub const BUILD_TIMESTAMP: u64 = 1722110947;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Wise Disk Cleaner Pro", BUILD_VERSION, BUILD_CHANNEL)
}
