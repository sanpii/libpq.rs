/**
 * Returns the thread safety status of the libpq library.
 *
 * See
 * [PQisthreadsafe](https://www.postgresql.org/docs/current/libpq-threading.html#LIBPQ-PQISTHREADSAFE).
 */
#[must_use]
pub fn is_thread_safe() -> bool {
    unsafe { pq_sys::PQisthreadsafe() != 0 }
}

pub type PgThreadLock = unsafe extern "C" fn(i32);

/**
 * Register a new locking callback.
 *
 * See
 * [Behavior in Threaded Programs](https://www.postgresql.org/docs/current/libpq-threading.html).
 */
#[must_use]
pub fn register_thread_lock(new_handler: Option<PgThreadLock>) -> Option<PgThreadLock> {
    unsafe { pq_sys::PQregisterThreadLock(new_handler) }
}

/**
 * Retrieve the current locking callback.
 *
 * See
 * [Behavior in Threaded Programs](https://www.postgresql.org/docs/current/libpq-threading.html).
 */
#[cfg(feature = "v19")]
#[must_use]
pub fn thread_lock() -> Option<PgThreadLock> {
    unsafe { pq_sys::PQgetThreadLock() }
}

#[cfg(test)]
mod test {
    #[test]
    fn thread() {
        assert!(crate::threading::is_thread_safe());
    }
}
