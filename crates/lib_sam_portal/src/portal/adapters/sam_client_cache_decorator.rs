use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use crate::portal::adapters::sam_client::{
    LoginOutcome, SamClient, SamClientError, SamCredentials,
};
use crate::portal::adapters::sam_pages::{SamStudent, StudentLessonsPage};

/// Decorates a [`SamClient`] so that repeated reads within a TTL are served from memory.
///
/// Sharing one instance between every gateway also lets them reuse each other's fetches. Only
/// successful reads are cached, and any login discards the cache because the session — and so
/// the visible data — may belong to a different user afterwards.
pub struct SamClientCacheDecorator {
    inner: Arc<dyn SamClient>,
    clock: Arc<dyn Clock>,
    ttl: CacheTtl,
    cache: Mutex<Cache>,
}

impl SamClientCacheDecorator {
    #[must_use]
    pub fn new(inner: Arc<dyn SamClient>, clock: Arc<dyn Clock>, ttl: CacheTtl) -> Self {
        Self {
            inner,
            clock,
            ttl,
            cache: Mutex::new(Cache::default()),
        }
    }
}

impl SamClient for SamClientCacheDecorator {
    fn login(&self, credentials: &SamCredentials) -> Result<LoginOutcome, SamClientError> {
        *self.cache() = Cache::default();

        self.inner.login(credentials)
    }

    fn students(&self) -> Result<Vec<SamStudent>, SamClientError> {
        self.read_through(
            self.ttl.students,
            |cache| cache.students.as_ref(),
            || self.inner.students(),
            |cache, entry| cache.students = Some(entry),
        )
    }

    fn student_lessons(&self, student_id: &str) -> Result<StudentLessonsPage, SamClientError> {
        self.read_through(
            self.ttl.lessons,
            |cache| cache.lessons.get(student_id),
            || self.inner.student_lessons(student_id),
            |cache, entry| {
                cache.lessons.insert(student_id.to_owned(), entry);
            },
        )
    }
}

impl SamClientCacheDecorator {
    fn read_through<T: Clone>(
        &self,
        ttl: Duration,
        cached: impl FnOnce(&Cache) -> Option<&Entry<T>>,
        fetch: impl FnOnce() -> Result<T, SamClientError>,
        store: impl FnOnce(&mut Cache, Entry<T>),
    ) -> Result<T, SamClientError> {
        let fresh: Option<T> =
            cached(&self.cache()).and_then(|entry| entry.fresh_value(self.clock.now(), ttl));

        if let Some(value) = fresh {
            return Ok(value);
        }

        let value: T = fetch()?;

        store(
            &mut self.cache(),
            Entry {
                value: value.clone(),
                stored_at: self.clock.now(),
            },
        );

        Ok(value)
    }

    fn cache(&self) -> MutexGuard<'_, Cache> {
        self.cache.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

pub trait Clock: Send + Sync {
    fn now(&self) -> Instant;
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Instant {
        Instant::now()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CacheTtl {
    pub students: Duration,
    pub lessons: Duration,
}

#[derive(Default)]
struct Cache {
    students: Option<Entry<Vec<SamStudent>>>,
    lessons: HashMap<String, Entry<StudentLessonsPage>>,
}

struct Entry<T> {
    value: T,
    stored_at: Instant,
}

impl<T: Clone> Entry<T> {
    fn fresh_value(&self, now: Instant, ttl: Duration) -> Option<T> {
        (now.saturating_duration_since(self.stored_at) < ttl).then(|| self.value.clone())
    }
}
