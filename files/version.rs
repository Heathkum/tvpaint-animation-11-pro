//! Static build info for Tvpaint Animation 11 Pro.

pub const BUILD_VERSION: &str  = "v3.2.19";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "52f26dac68e3";
pub const BUILD_TIMESTAMP: u64 = 1755361737;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Tvpaint Animation 11 Pro", BUILD_VERSION, BUILD_CHANNEL)
}
