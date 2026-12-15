//! Static build info for Reallusion Headshot Plug In.

pub const BUILD_VERSION: &str  = "v4.9.7";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "0363d9c71749";
pub const BUILD_TIMESTAMP: u64 = 1775750096;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Reallusion Headshot Plug In", BUILD_VERSION, BUILD_CHANNEL)
}
