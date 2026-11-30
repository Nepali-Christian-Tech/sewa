//! Rate limits for login and invite acceptance, kept in memory.
//!
//! Each key (an email or an address) may have a few failures inside a
//! time window; then it must wait. Memory is fine here: a restart forgets
//! the counts, which is harmless, and nothing needs to be shared between
//! servers (there is one).

use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub struct Limiter {
    max_failures: usize,
    window: Duration,
    /// Key → times of recent failures, oldest first.
    failures: Mutex<HashMap<String, VecDeque<Instant>>>,
}

impl Limiter {
    pub fn new(max_failures: usize, window: Duration) -> Self {
        Limiter {
            max_failures,
            window,
            failures: Mutex::new(HashMap::new()),
        }
    }

    /// `Err(seconds to wait)` when `key` has used up its failures.
    /// `now` is passed in so tests can move time forward.
    pub fn check(&self, key: &str, now: Instant) -> Result<(), u64> {
        let mut map = self.failures.lock().unwrap_or_else(|p| p.into_inner());
        let Some(times) = map.get_mut(key) else {
            return Ok(());
        };
        self.forget_old(times, now);
        if times.len() < self.max_failures {
            return Ok(());
        }
        let oldest = times.front().copied().unwrap_or(now);
        let wait = self.window.saturating_sub(now.duration_since(oldest));
        Err(wait.as_secs().max(1))
    }

    pub fn record_failure(&self, key: &str, now: Instant) {
        let mut map = self.failures.lock().unwrap_or_else(|p| p.into_inner());
        let times = map.entry(key.to_string()).or_default();
        self.forget_old(times, now);
        times.push_back(now);
        // Keep the map small: drop keys whose failures have all expired.
        if map.len() > 10_000 {
            let window = self.window;
            map.retain(|_, t| {
                t.back()
                    .is_some_and(|last| now.duration_since(*last) < window)
            });
        }
    }

    /// A success clears the key, so a typo or two never builds up.
    pub fn clear(&self, key: &str) {
        self.failures
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .remove(key);
    }

    fn forget_old(&self, times: &mut VecDeque<Instant>, now: Instant) {
        while times
            .front()
            .is_some_and(|t| now.duration_since(*t) >= self.window)
        {
            times.pop_front();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_after_the_limit_until_the_window_passes() {
        let limiter = Limiter::new(3, Duration::from_secs(60));
        let start = Instant::now();
        for i in 0..3 {
            assert_eq!(limiter.check("k", start), Ok(()), "attempt {i}");
            limiter.record_failure("k", start);
        }
        let wait = limiter
            .check("k", start + Duration::from_secs(10))
            .unwrap_err();
        assert_eq!(wait, 50);
        assert_eq!(limiter.check("other", start), Ok(()));
        assert_eq!(limiter.check("k", start + Duration::from_secs(61)), Ok(()));
    }

    #[test]
    fn success_clears() {
        let limiter = Limiter::new(1, Duration::from_secs(60));
        let now = Instant::now();
        limiter.record_failure("k", now);
        assert!(limiter.check("k", now).is_err());
        limiter.clear("k");
        assert_eq!(limiter.check("k", now), Ok(()));
    }
}
