/**
 * [Behavior in Threaded Programs](https://www.postgresql.org/docs/current/libpq-threading.html)
 */
impl Connection {
    /**
     * Returns the thread safety status of the libpq library.
     *
     * See
     * [PQisthreadsafe](https://www.postgresql.org/docs/current/libpq-threading.html#LIBPQ-PQISTHREADSAFE).
     */
    #[must_use]
    #[deprecated(since = "6.1.0", note = "Uses libpq::threading::is_thread_safe instead")]
    pub fn is_thread_safe() -> bool {
        crate::threading::is_thread_safe()
    }
}
