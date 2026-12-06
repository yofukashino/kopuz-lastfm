use crate::scrobbler::Track;
use kopuz_plugin_sdk::integration::NowPlaying;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn now() -> u64 {
    return SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
}

pub fn convert(t: &NowPlaying) -> Track {
    return Track {
        artist: t.artist.clone(),
        title: t.title.clone(),
        album: (!t.album.is_empty()).then(|| t.album.clone()),
        duration_secs: (t.duration_ms.unwrap_or_default() / 1000)
            .try_into()
            .unwrap_or(u32::MAX),
        mbid: t.musicbrainz_recording_id.clone(),
    };
}

pub fn storage_key(username: &str) -> String {
    return format!("session:{username}");
}

pub fn api_error(body: &serde_json::Value) -> Option<String> {
    body.get("error")?;
    return Some(
        body.get("message")
            .and_then(|m| m.as_str())
            .unwrap_or("Request refused by Last.fm")
            .to_string(),
    );
}
