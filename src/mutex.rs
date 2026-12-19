//! The crate's poison-tolerant mutex lock.
//!
//! A panic taken while a lock was held must not wedge the rest of the
//! process, so the mutex locks that recover from poison go through [`lock`]:
//! a poisoned mutex still yields its guard instead of failing. The helper
//! takes the mutex through [`Borrow`], so one call shape covers a field's
//! `&Mutex<T>`, a `&Arc<Mutex<T>>`, and a value that is already `&Mutex<T>`.

use std::borrow::Borrow;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// Locks `mutex`, recovering the guard even when the mutex is poisoned.
///
/// `mutex` may be `&Mutex<T>` (a field, a static, or a plain reference),
/// `&Arc<Mutex<T>>`, or any other [`Borrow`] of the mutex it locks; the
/// guard carries the same borrow as the reference passed in. Only poison is
/// recovered, and the recovered guard holds the mutex's data as it stood at
/// recovery time.
pub fn lock<T, M>(mutex: &M) -> MutexGuard<'_, T>
where
    M: Borrow<Mutex<T>>,
{
    mutex
        .borrow()
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[test]
    fn a_poisoned_mutex_still_yields_its_guard() {
        let value = Arc::new(Mutex::new(5));
        let for_thread = Arc::clone(&value);
        let _ = std::thread::spawn(move || {
            let _guard = for_thread.lock().unwrap();
            panic!("poison the mutex under its guard");
        })
        .join();
        assert!(
            value.is_poisoned(),
            "the thread's panic must poison the mutex"
        );
        assert_eq!(*lock(&value), 5, "a poisoned mutex must still lock");
    }

    #[test]
    fn a_plain_mutex_locks_and_writes_through_the_helper() {
        let value = Mutex::new(0);
        *lock(&value) = 7;
        assert_eq!(*lock(&value), 7);
    }
}
