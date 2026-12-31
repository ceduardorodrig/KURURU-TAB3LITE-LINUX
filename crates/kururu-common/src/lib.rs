//! Helpers shared by the Kururu daemons.

use std::time::{SystemTime, UNIX_EPOCH};

/// Brasília is a fixed UTC-3: Brazil abolished DST in 2019.
const UTC_OFFSET_SECS: u64 = 3 * 3600;

/// Returns "[HH:MM:SS]" in Brasília time. Pure Rust, no libc / TZ database lookup required.
pub fn timestamp_str() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    format_timestamp(secs)
}

/// Formats seconds since the Unix epoch as the Brasília wall-clock time of day.
fn format_timestamp(unix_secs: u64) -> String {
    let local = unix_secs.saturating_sub(UTC_OFFSET_SECS);
    let h = (local / 3600) % 24;
    let m = (local / 60) % 60;
    let s = local % 60;
    format!("[{:02}:{:02}:{:02}]", h, m, s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_the_brasilia_time_of_day() {
        assert_eq!(format_timestamp(0), "[00:00:00]");
        assert_eq!(format_timestamp(3 * 3600 + 3661), "[01:01:01]");
        assert_eq!(format_timestamp(86_400 + 2 * 3600), "[23:00:00]");
    }
}
