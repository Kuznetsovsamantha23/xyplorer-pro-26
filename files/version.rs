//! Static build info for Xyplorer Pro 26.

pub const BUILD_VERSION: &str  = "v4.0.2";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "eb963e27871f";
pub const BUILD_TIMESTAMP: u64 = 1709406154;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Xyplorer Pro 26", BUILD_VERSION, BUILD_CHANNEL)
}
