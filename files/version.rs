//! Static build info for Red Giant Vfx Suite 5.

pub const BUILD_VERSION: &str  = "v3.7.4";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "969d9a76df2b";
pub const BUILD_TIMESTAMP: u64 = 1717998492;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Red Giant Vfx Suite 5", BUILD_VERSION, BUILD_CHANNEL)
}
