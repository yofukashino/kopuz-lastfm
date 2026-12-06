/// API URL
pub const API_ROOT: &str = "https://ws.audioscrobbler.com/2.0/";

/// Seconds between retries
pub const RETRY_AFTER_SECS: u64 = 60;

/// Retry queue limit
pub const RETRY_LIMIT: usize = 50;
