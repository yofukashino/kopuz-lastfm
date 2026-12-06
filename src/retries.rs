use crate::consts::{RETRY_AFTER_SECS, RETRY_LIMIT};
use std::collections::{BTreeMap, VecDeque};

#[derive(Default)]
pub struct Retries {
    queue: VecDeque<(BTreeMap<String, String>, u64)>,
}

impl Retries {
    pub fn add(&mut self, request: BTreeMap<String, String>, now: u64) {
        if self.queue.len() >= RETRY_LIMIT {
            self.queue.pop_front();
        }
        self.queue.push_back((request, now));
    }

    pub fn due(&mut self, now: u64) -> Vec<BTreeMap<String, String>> {
        let (due, wait): (VecDeque<_>, VecDeque<_>) = self
            .queue
            .drain(..)
            .partition(|(_, at)| now.saturating_sub(*at) >= RETRY_AFTER_SECS);

        self.queue = wait;
        due.into_iter().map(|(r, _)| r).collect()
    }

    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }
}
