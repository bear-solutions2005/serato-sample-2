//! Static build info for Serato Sample 2.

pub const BUILD_VERSION: &str  = "v1.8.28";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "b4c63aab4bdd";
pub const BUILD_TIMESTAMP: u64 = 1724367298;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Serato Sample 2", BUILD_VERSION, BUILD_CHANNEL)
}
