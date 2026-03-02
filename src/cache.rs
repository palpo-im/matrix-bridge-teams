use std::sync::Arc;
use std::time::Duration;

pub struct AsyncTimedCache<T> {
    ttl: Duration,
}

impl<T: Clone + Send + Sync + 'static> AsyncTimedCache<T> {
    pub fn new(ttl: Duration) -> Self {
        Self { ttl }
    }
}
