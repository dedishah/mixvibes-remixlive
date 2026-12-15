//! Static build info for Mixvibes Remixlive.

pub const BUILD_VERSION: &str  = "v2.7.7";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "3d39f76513d9";
pub const BUILD_TIMESTAMP: u64 = 1767545918;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Mixvibes Remixlive", BUILD_VERSION, BUILD_CHANNEL)
}
