use crate::requests;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub struct Track {
    pub artist: String,
    pub title: String,
    pub album: Option<String>,
    pub duration_secs: u32,
    pub mbid: Option<String>,
}

fn format_track_info(track: &Track) -> Vec<(&'static str, String)> {
    let mut track_info = vec![
        ("artist", track.artist.clone()),
        ("track", track.title.clone()),
    ];

    if let Some(album) = &track.album {
        track_info.push(("album", album.clone()));
    }

    if track.duration_secs > 0 {
        track_info.push(("duration", track.duration_secs.to_string()));
    }

    if let Some(mbid) = &track.mbid {
        track_info.push(("mbid", mbid.clone()));
    }

    return track_info;
}

fn scrobble_eligible(duration_secs: u32, played_secs: u32) -> bool {
    return duration_secs > 30 && played_secs >= (duration_secs / 2).min(240);
}

pub fn now_playing_request(
    api_key: &str,
    secret: &str,
    sk: &str,
    t: &Track,
) -> BTreeMap<String, String> {
    return requests::signed_request(
        "track.updateNowPlaying",
        api_key,
        secret,
        Some(sk),
        &format_track_info(t),
    );
}

pub fn scrobble_request(
    api_key: &str,
    secret: &str,
    sk: &str,
    track: &Track,
    started_unix: u64,
) -> BTreeMap<String, String> {
    let mut extra = format_track_info(track);
    extra.push(("timestamp", started_unix.to_string()));

    return requests::signed_request("track.scrobble", api_key, secret, Some(sk), &extra);
}

#[derive(Debug, PartialEq)]
pub enum Action {
    NowPlaying(Track),
    Scrobble { track: Track, started_unix: u64 },
}

#[derive(Default)]
pub struct Tracker {
    current: Option<Track>,
    started_unix: u64,
    played_secs: u32,
    running_since: Option<u64>,
}

impl Tracker {
    pub fn start(&mut self, track: Track, now: u64) -> Vec<Action> {
        let mut output = self.finish(now);

        self.started_unix = now;
        self.played_secs = 0;
        self.running_since = Some(now);
        self.current = Some(track.clone());

        output.push(Action::NowPlaying(track));
        return output;
    }

    pub fn pause(&mut self, now: u64) -> Vec<Action> {
        if let Some(s) = self.running_since.take() {
            self.played_secs += now.saturating_sub(s).try_into().unwrap_or(u32::MAX);
        }
        
        return vec![];
    }

    pub fn resume(&mut self, now: u64) -> Vec<Action> {
        if self.current.is_some() && self.running_since.is_none() {
            self.running_since = Some(now);
        }

        return vec![];
    }

    pub fn finish(&mut self, now: u64) -> Vec<Action> {
        self.pause(now);
        let mut output = vec![];

        if let Some(track) = self.current.take() {
            if scrobble_eligible(track.duration_secs, self.played_secs) {
                output.push(Action::Scrobble {
                    track: track,
                    started_unix: self.started_unix,
                });
            }
        }

        self.played_secs = 0;

        return output;
    }
}
