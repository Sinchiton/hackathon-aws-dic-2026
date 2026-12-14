use std::sync::Mutex;
use std::time::Instant;

const BUCKET_CAPACITY: f64 = 10.0;
const RATE_LIMIT_WINDOW_SECS: f64 = 60.0;
const REFILL_PER_SEC: f64 = BUCKET_CAPACITY / RATE_LIMIT_WINDOW_SECS;

pub(super) struct RateLimiter {
    state: Mutex<Bucket>,
}

struct Bucket {
    tokens: f64,
    updated: Instant,
}

impl RateLimiter {
    pub(super) fn new() -> Self {
        Self {
            state: Mutex::new(Bucket {
                tokens: BUCKET_CAPACITY,
                updated: Instant::now(),
            }),
        }
    }

    pub(super) fn try_acquire(&self) -> bool {
        let Ok(mut bucket) = self.state.lock() else {
            return false;
        };
        let now = Instant::now();
        let elapsed = now.duration_since(bucket.updated).as_secs_f64();
        bucket.tokens = (bucket.tokens + elapsed * REFILL_PER_SEC).min(BUCKET_CAPACITY);
        bucket.updated = now;
        if bucket.tokens < 1.0 {
            false
        } else {
            bucket.tokens -= 1.0;
            true
        }
    }
}
