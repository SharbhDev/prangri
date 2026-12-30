//! The one `mmap` declaration for `pn-ffi`.

use core::ffi::{c_int, c_void};

unsafe extern "C" {
    // 32-bit glibc `mmap` takes a 32-bit `off_t`. `mmap64` takes `off64_t` on every
    // glibc target. musl and macOS `mmap` already take a 64-bit offset.
    #[cfg_attr(all(target_os = "linux", target_env = "gnu"), link_name = "mmap64")]
    pub(crate) fn mmap(
        addr: *mut c_void,
        len: usize,
        prot: c_int,
        flags: c_int,
        fd: c_int,
        offset: i64,
    ) -> *mut c_void;
}
