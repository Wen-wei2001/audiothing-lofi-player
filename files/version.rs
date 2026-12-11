//! Static build info for Audiothing Lofi Player.

pub const BUILD_VERSION: &str  = "v4.1.9";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "c75b0911c66b";
pub const BUILD_TIMESTAMP: u64 = 1731414954;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Audiothing Lofi Player", BUILD_VERSION, BUILD_CHANNEL)
}
