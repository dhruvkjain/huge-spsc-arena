//! Minimal NUMA helpers (Linux, feature `numa`).
//!
//! These wrap the raw `set_mempolicy` / `mbind` / `getcpu` syscalls. They are
//! deliberately small: topology discovery is left to `numactl` or `hwloc` so the
//! crate does not grow a libnuma dependency.

use std::io;
use std::ptr;

const MPOL_BIND: libc::c_int = 2;
const MPOL_MF_MOVE: libc::c_uint = 1 << 1;
const MAX_NODES: usize = 1024;
const BITS_PER_WORD: usize = usize::BITS as usize;

fn node_mask(node: usize) -> io::Result<[usize; MAX_NODES / BITS_PER_WORD]> {
    if node >= MAX_NODES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "NUMA node index out of range",
        ));
    }

    let mut mask = [0usize; MAX_NODES / BITS_PER_WORD];
    mask[node / BITS_PER_WORD] |= 1usize << (node % BITS_PER_WORD);
    Ok(mask)
}

/// Bind the calling thread's future allocations to `node` (`MPOL_BIND`).
///
/// Call this **before** first-touching arena memory.
pub fn bind_current_thread(node: usize) -> io::Result<()> {
    let mask = node_mask(node)?;

    // SAFETY: `mask` is a valid nodemask of `MAX_NODES` bits for the duration of
    // the syscall.
    let rc = unsafe { libc::syscall(libc::SYS_set_mempolicy, MPOL_BIND, mask.as_ptr(), MAX_NODES) };

    if rc == -1 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

/// Bind an existing mapping to `node`, moving already-faulted pages
/// (`MPOL_MF_MOVE`).
///
/// # Safety
///
/// `ptr..ptr + len` must be a live mapping.
pub unsafe fn bind_region(ptr: *mut u8, len: usize, node: usize) -> io::Result<()> {
    let mask = node_mask(node)?;

    // SAFETY: the caller guarantees the mapping range; `mask` outlives the call.
    let rc = unsafe {
        libc::syscall(
            libc::SYS_mbind,
            ptr,
            len,
            MPOL_BIND,
            mask.as_ptr(),
            MAX_NODES,
            MPOL_MF_MOVE,
        )
    };

    if rc == -1 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

/// CPU and NUMA node the calling thread is currently running on.
pub fn current_cpu_and_node() -> io::Result<(usize, Option<usize>)> {
    let mut cpu: libc::c_uint = 0;
    let mut node: libc::c_uint = 0;

    // SAFETY: both pointers are valid for writes; the third argument may be null.
    let rc = unsafe {
        libc::syscall(
            libc::SYS_getcpu,
            &mut cpu as *mut libc::c_uint,
            &mut node as *mut libc::c_uint,
            ptr::null_mut::<libc::c_void>(),
        )
    };

    if rc == -1 {
        return Err(io::Error::last_os_error());
    }

    Ok((cpu as usize, Some(node as usize)))
}
