use std::io;

use crate::error::{ArenaError, Result};

/// Pin the calling thread to a logical core index.
///
/// The index is into the list returned by `core_affinity::get_core_ids`, which
/// is not guaranteed to match an OS CPU id. Use it together with a NUMA memory
/// policy for predictable first-touch placement.
pub fn pin_to_core(core: usize) -> Result<()> {
    let ids = core_affinity::get_core_ids()
        .ok_or(ArenaError::Unsupported("could not enumerate logical cores"))?;

    let id = ids
        .get(core)
        .cloned()
        .ok_or(ArenaError::Invariant("core index out of range"))?;

    if core_affinity::set_for_current(id) {
        Ok(())
    } else {
        Err(ArenaError::Io(io::Error::other(format!(
            "failed to pin thread to core {core}"
        ))))
    }
}
