pub type Oid = u32;
#[cfg(feature = "v19")]
pub type Oid8 = u64;

// @see https://github.com/postgres/postgres/blob/REL_12_2/src/include/postgres_ext.h#L34
pub(crate) const INVALID: Oid = 0;
