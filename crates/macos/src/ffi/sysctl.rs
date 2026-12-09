//! The system's counters read by name (`sysctlbyname`).

use std::io;
use std::mem::size_of;

/// The bytes of swap in use now (`vm.swapusage`), read without root and without a process.
pub fn swap_used() -> io::Result<u64> {
    let mut usage = libc::xsw_usage { xsu_total: 0, xsu_avail: 0, xsu_used: 0, xsu_pagesize: 0, xsu_encrypted: 0 };
    let mut length = size_of::<libc::xsw_usage>();
    // SAFETY: the name is a NUL-terminated literal; `usage` is valid and writable for `length` bytes, the length
    // passed, and `length` is a valid `size_t`; the new-value pointer is null with length 0, so nothing is set.
    let result = unsafe {
        libc::sysctlbyname(c"vm.swapusage".as_ptr(), (&raw mut usage).cast(), &raw mut length, std::ptr::null_mut(), 0)
    };
    super::check(result)?;
    if length != size_of::<libc::xsw_usage>() {
        return Err(io::Error::from(io::ErrorKind::InvalidData));
    }
    Ok(usage.xsu_used)
}

#[cfg(test)]
mod tests {
    mod positive {
        use crate::ffi::sysctl::swap_used;

        #[test]
        fn swap_used_answers_on_this_mac() {
            assert!(swap_used().is_ok());
        }
    }
}
