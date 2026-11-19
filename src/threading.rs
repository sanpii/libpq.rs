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

#[cfg(test)]
mod test {
    #[test]
    fn thread() {
        assert!(crate::threading::is_thread_safe());
    }
}
