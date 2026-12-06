/// API URL
pub const API_ROOT: &str = "https://ws.audioscrobbler.com/2.0/";

/// last.fm API URL
pub const LAST_FM_AUTH_API: &str = "https://www.last.fm/api/auth/";

/// Seconds between retries
pub const RETRY_AFTER_SECS: u64 = 60;

/// Retry queue limit
pub const RETRY_LIMIT: usize = 50;

/// Callback port for sign in
pub const CALLBACK_PORT: u16 = 41258;

/// Callback path for sign in
pub const CALLBACK_PATH: &str = "/lastfm/callback";

/// Key for session token
pub const SESSION_SLOT: &str = "session";
