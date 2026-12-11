//! Static build info for Golaem Crowd.

pub const BUILD_VERSION: &str  = "v4.2.13";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "233e2b29a4fb";
pub const BUILD_TIMESTAMP: u64 = 1718772189;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Golaem Crowd", BUILD_VERSION, BUILD_CHANNEL)
}
