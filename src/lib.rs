pub mod consts;
pub mod requests;
pub mod retries;
pub mod scrobbler;
pub mod user;
pub mod util;

use crate::consts::{
    API_ROOT, CALLBACK_PATH, CALLBACK_PORT, LAST_FM_AUTH_API, RETRY_AFTER_SECS, SESSION_SLOT,
};
use crate::retries::Retries;
use crate::scrobbler::{Action, Tracker};

use kopuz_plugin_sdk::SourceError;
use kopuz_plugin_sdk::browser;
use kopuz_plugin_sdk::http::Client;
use kopuz_plugin_sdk::integration::{Integration, PlaybackEvent, Settings, storage};
use std::cell::RefCell;
use std::collections::BTreeMap;
use url::Url;

pub struct LastFm {
    http: Client,
    key: String,
    secret: String,
    sk: RefCell<String>,
    sign_in_failed_at: RefCell<Option<u64>>,
    tracker: RefCell<Tracker>,
    retries: RefCell<Retries>,
}

struct Failure {
    error: SourceError,
    retryable: bool,
}

impl LastFm {
    fn call(&self, params: &BTreeMap<String, String>) -> Result<serde_json::Value, Failure> {
        let pairs = user::form_encode_pairs(params);

        let response = self
            .http
            .post(API_ROOT)
            .form(&pairs)
            .send()
            .map_err(|e| Failure {
                error: SourceError::from(e),
                retryable: true,
            })?;

        if !response.is_success() {
            let status = response.status();
            return Err(Failure {
                error: SourceError::from_status(status, "last.fm"),
                retryable: status >= 500 || status == 429,
            });
        }

        let body: serde_json::Value = response.json().unwrap_or(serde_json::Value::Null);

        if let Some(msg) = util::api_error(&body) {
            return Err(Failure {
                error: SourceError::Backend(msg),
                retryable: matches!(
                    body.get("error")
                        .and_then(|c| c.as_u64())
                        .unwrap_or_default(),
                    11 | 16 | 29
                ),
            });
        }

        Ok(body)
    }

    fn signed_in(&self) -> bool {
        return !self.sk.borrow().is_empty();
    }

    fn can_sign_in(&self) -> bool {
        return !self.signed_in() && !self.key.is_empty() && !self.secret.is_empty();
    }

    fn browser_sign_in(&self) -> Result<(), SourceError> {
        if self.key.is_empty() || self.secret.is_empty() {
            return Err(SourceError::InvalidInput(
                "last.fm needs the API key and shared secret".into(),
            ));
        }

        let authorize_url = Url::parse_with_params(
            LAST_FM_AUTH_API,
            &[
                ("api_key", self.key.to_owned()),
                (
                    "cb",
                    format!("http://127.0.0.1:{CALLBACK_PORT}{CALLBACK_PATH}").to_owned(),
                ),
            ],
        )
        .map_err(|e| SourceError::Backend(e.to_string()))?;

        let token = browser::sign_in(authorize_url.as_str(), CALLBACK_PORT, CALLBACK_PATH)
            .map_err(|e| SourceError::Backend(browser::message(&e)))?
            .param("token")
            .ok_or_else(|| SourceError::Backend("last.fm sent no token".into()))?;

        let session_key = user::parse_session_key(
            &self
                .call(&user::get_session_request(&self.key, &self.secret, &token))
                .map_err(|f| f.error)?,
        )
        .ok_or_else(|| SourceError::Backend("last.fm sent no session".into()))?;

        if let Err(e) = storage::put(&util::storage_key(SESSION_SLOT), session_key.as_bytes()) {
            kopuz_plugin_sdk::warn!("could not keep the last.fm session: {e}");
        }

        *self.sk.borrow_mut() = session_key;
        Ok(())
    }

    fn ensure_session(&self, time: u64) -> bool {
        if self.signed_in() {
            return true;
        }

        let on_cooldown = self
            .sign_in_failed_at
            .borrow()
            .is_some_and(|at| time.saturating_sub(at) < RETRY_AFTER_SECS * 5);

        if !self.can_sign_in() || on_cooldown {
            return false;
        }

        return match self.browser_sign_in() {
            Ok(()) => true,
            Err(e) => {
                kopuz_plugin_sdk::warn!("last.fm sign-in failed: {}", e.message());
                *self.sign_in_failed_at.borrow_mut() = Some(time);
                false
            }
        };
    }

    fn send(&self, request: BTreeMap<String, String>, what: &str, time: u64, retry: bool) {
        if let Err(f) = self.call(&request) {
            kopuz_plugin_sdk::warn!("last.fm {what} failed: {}", f.error.message());

            if retry && f.retryable {
                self.retries.borrow_mut().add(request, time);
            }
        }
    }

    fn retry_due(&self, time: u64) {
        let due = self.retries.borrow_mut().due(time);

        for req in due {
            if let Err(f) = self.call(&req) {
                kopuz_plugin_sdk::warn!("last.fm request failed: {}", f.error.message());
            }
        }
    }
}

impl Integration for LastFm {
    fn open(settings: Settings) -> Self {
        let sk = storage::get(&util::storage_key(SESSION_SLOT))
            .ok()
            .flatten()
            .and_then(|b| String::from_utf8(b).ok())
            .unwrap_or_default();

        return LastFm {
            key: settings.get("api_key").unwrap_or_default().to_owned(),
            secret: settings.get("secret").unwrap_or_default().to_owned(),
            sign_in_failed_at: RefCell::new(None),
            tracker: RefCell::new(Tracker::default()),
            retries: RefCell::new(Retries::default()),
            sk: RefCell::new(sk),
            http: Client::new(),
        };
    }

    fn validate(&self) -> Result<(), SourceError> {
        if self.can_sign_in() {
            return self.browser_sign_in();
        }
        if self.signed_in() {
            return Ok(());
        }
        return Err(SourceError::InvalidInput(
            "last.fm needs the API key, shared secret, username and password".into(),
        ));
    }

    fn on_playback(&self, event: PlaybackEvent) {
        let time = util::now();
        if !self.ensure_session(time) {
            return;
        }

        self.retry_due(time);
        let actions = {
            let mut tracker = self.tracker.borrow_mut();
            match event {
                PlaybackEvent::Started(s) => tracker.start(util::convert(&s.track), time),
                PlaybackEvent::Paused(_) => tracker.pause(time),
                PlaybackEvent::Resumed(_) => tracker.resume(time),
                PlaybackEvent::Seeked(_) => vec![],
                PlaybackEvent::Stopped => tracker.finish(time),
            }
        };

        let session_key = self.sk.borrow().clone();

        for action in actions {
            if let Action::NowPlaying(track) = action {
                self.send(
                    scrobbler::now_playing_request(&self.key, &self.secret, &session_key, &track),
                    "now playing",
                    time,
                    false,
                )
            } else if let Action::Scrobble {
                track,
                started_unix,
            } = action
            {
                self.send(
                    scrobbler::scrobble_request(
                        &self.key,
                        &self.secret,
                        &session_key,
                        &track,
                        started_unix,
                    ),
                    "scrobble",
                    time,
                    true,
                )
            }
        }
    }
}

kopuz_plugin_sdk::export_integration!(LastFm);
