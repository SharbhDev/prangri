//! Linux kiosk runtime guards for `pn-ffi --features sbc-kms`.
//!
//! [`SignalFd`] blocks `SIGINT`, `SIGTERM`, `SIGUSR1`, and `SIGUSR2` and delivers
//! them through a pollable descriptor. [`VtGuard`] puts a virtual terminal into
//! process-controlled switch mode, graphics mode, and keyboard-off mode, and
//! restores the saved modes on drop, unwind, or explicit restore.

use std::path::Path;

use crate::sbc_kms::{KmsError, sanitize_drm_path_for_error, validate_drm_device_path};

/// Default VT node when `SRX_VT_DEVICE` is unset.
pub const DEFAULT_VT_DEVICE: &str = "/dev/tty";
/// Highest accepted VT number in `/dev/ttyN`.
pub const MAX_VT_NUMBER: u32 = 63;
/// Maximum count of signal records read from one `signalfd` read.
pub const MAX_SIGNAL_RECORDS: usize = 16;

fn vt_err(path: &Path, detail: impl Into<String>) -> KmsError {
    KmsError::Vt {
        path: sanitize_drm_path_for_error(path),
        detail: detail.into(),
    }
}

/// Validates a VT path with the DRM path rules, then requires `/dev/tty` or
/// `/dev/ttyN` with `N` in `0..=63` and no leading zero.
pub fn validate_vt_device_path(path: &Path) -> Result<(), KmsError> {
    if let Err(err) = validate_drm_device_path(path) {
        let detail = match err {
            KmsError::DeviceUnavailable { detail, .. } => detail.replace("DRM device", "VT"),
            other => other.to_string(),
        };
        return Err(vt_err(path, detail));
    }
    let raw = path.to_string_lossy();
    let Some(index) = raw.strip_prefix("/dev/tty") else {
        return Err(vt_err(path, "VT path must be /dev/tty or /dev/ttyN"));
    };
    if index.is_empty() {
        return Ok(());
    }
    let digits_ok = index.len() <= 2
        && index.bytes().all(|b| b.is_ascii_digit())
        && !(index.len() == 2 && index.starts_with('0'));
    match index.parse::<u32>() {
        Ok(n) if digits_ok && n <= MAX_VT_NUMBER => Ok(()),
        _ => Err(vt_err(
            path,
            format!("VT path must be /dev/tty or /dev/ttyN with N in 0..={MAX_VT_NUMBER}"),
        )),
    }
}

/// Resolves the VT path from `SRX_VT_DEVICE` or [`DEFAULT_VT_DEVICE`].
///
/// Returns `(path, explicit)`. An explicit path makes VT setup failures fatal.
#[must_use]
pub fn vt_device_path() -> (std::path::PathBuf, bool) {
    match std::env::var_os("SRX_VT_DEVICE").filter(|v| !v.is_empty()) {
        Some(v) => (std::path::PathBuf::from(v), true),
        None => (std::path::PathBuf::from(DEFAULT_VT_DEVICE), false),
    }
}

/// Pollable descriptor for the four kiosk session signals.
pub struct SignalFd {
    #[cfg(target_os = "linux")]
    inner: linux::LinuxSignalFd,
    #[cfg(not(target_os = "linux"))]
    _unsupported: (),
}

impl SignalFd {
    /// Blocks the session signals for this thread and opens a `signalfd`.
    ///
    /// Call it before any other thread starts, so every thread inherits the mask.
    pub fn block_session_signals() -> Result<Self, KmsError> {
        #[cfg(target_os = "linux")]
        {
            Ok(Self {
                inner: linux::LinuxSignalFd::open()?,
            })
        }
        #[cfg(not(target_os = "linux"))]
        {
            Err(KmsError::UnsupportedHost)
        }
    }

    /// Returns the raw descriptor for `poll`.
    #[cfg(target_os = "linux")]
    #[must_use]
    pub fn raw_fd(&self) -> std::os::unix::io::RawFd {
        self.inner.raw_fd()
    }

    /// Reads pending signal numbers without blocking.
    pub fn read_signals(&mut self) -> Result<Vec<u32>, KmsError> {
        #[cfg(target_os = "linux")]
        {
            self.inner.read_signals()
        }
        #[cfg(not(target_os = "linux"))]
        {
            Err(KmsError::UnsupportedHost)
        }
    }
}

/// Maximum descriptor count for [`poll_readable`].
pub const MAX_POLL_FDS: usize = 16;

/// Blocks in `poll` with [`crate::sbc_session::RUN_POLL_TIMEOUT_MS`] (no timeout)
/// until at least one descriptor is readable, hung up, or in error.
///
/// Returns one flag for each descriptor. An `EINTR` wake returns all `false`.
#[cfg(target_os = "linux")]
pub fn poll_readable(fds: &[std::os::unix::io::RawFd]) -> Result<Vec<bool>, KmsError> {
    linux::poll_readable(fds)
}

/// Sends `SIGTERM` to the child display process `pid`.
#[cfg(target_os = "linux")]
pub fn send_sigterm(pid: u32) -> Result<(), KmsError> {
    linux::send_sigterm(pid)
}

/// Returns `sysconf(_SC_CLK_TCK)`, the tick rate of `/proc/<pid>/stat`. `0` on error.
#[cfg(target_os = "linux")]
#[must_use]
pub fn clock_ticks_per_sec() -> u64 {
    linux::clock_ticks_per_sec()
}

/// Saved VT state with process-controlled switching enabled.
pub struct VtGuard {
    #[cfg(target_os = "linux")]
    inner: linux::LinuxVtGuard,
    #[cfg(not(target_os = "linux"))]
    _unsupported: (),
}

impl VtGuard {
    /// Validates and opens `path`, saves its modes, and enables `VT_PROCESS`
    /// switching with `SIGUSR1` release and `SIGUSR2` acquire signals.
    ///
    /// Block the session signals with [`SignalFd`] first. An unblocked
    /// `SIGUSR1` terminates the process on the first VT switch.
    pub fn open(path: &Path) -> Result<Self, KmsError> {
        validate_vt_device_path(path)?;
        #[cfg(target_os = "linux")]
        {
            Ok(Self {
                inner: linux::LinuxVtGuard::open(path)?,
            })
        }
        #[cfg(not(target_os = "linux"))]
        {
            Err(KmsError::UnsupportedHost)
        }
    }

    /// Allows the pending switch away (`VT_RELDISP 1`).
    pub fn ack_release(&self) -> Result<(), KmsError> {
        #[cfg(target_os = "linux")]
        {
            self.inner.reldisp(1, "vt_release")
        }
        #[cfg(not(target_os = "linux"))]
        {
            Err(KmsError::UnsupportedHost)
        }
    }

    /// Confirms the switch back (`VT_RELDISP VT_ACKACQ`).
    pub fn ack_acquire(&self) -> Result<(), KmsError> {
        #[cfg(target_os = "linux")]
        {
            self.inner.reldisp(2, "vt_acquire")
        }
        #[cfg(not(target_os = "linux"))]
        {
            Err(KmsError::UnsupportedHost)
        }
    }

    /// Restores the saved keyboard, display, and switch modes once.
    pub fn restore(&mut self) {
        #[cfg(target_os = "linux")]
        self.inner.restore();
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use super::*;
    use core::ffi::{c_int, c_ulong, c_void};
    use std::fs::{File, OpenOptions};
    use std::io::Read;
    use std::os::unix::fs::OpenOptionsExt;
    use std::os::unix::io::{AsRawFd, FromRawFd, RawFd};

    use crate::sbc_session::{SIGINT, SIGTERM, SIGUSR1, SIGUSR2};

    const O_NOCTTY: i32 = 0o400;
    const O_NONBLOCK: i32 = 0o4000;
    const O_CLOEXEC: i32 = 0o2000000;
    const SIG_BLOCK: c_int = 0;
    const SIG_SETMASK: c_int = 2;
    const SIGNALFD_SIGINFO_BYTES: usize = 128;

    const KDSETMODE: c_ulong = 0x4B3A;
    const KDGETMODE: c_ulong = 0x4B3B;
    const KDGKBMODE: c_ulong = 0x4B44;
    const KDSKBMODE: c_ulong = 0x4B45;
    const VT_GETMODE: c_ulong = 0x5601;
    const VT_SETMODE: c_ulong = 0x5602;
    const VT_RELDISP: c_ulong = 0x5605;
    const KD_GRAPHICS: c_ulong = 1;
    const K_OFF: c_ulong = 4;
    const VT_PROCESS: i8 = 1;

    #[repr(C, align(8))]
    struct SigSet([u8; 128]);

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct VtMode {
        mode: i8,
        waitv: i8,
        relsig: i16,
        acqsig: i16,
        frsig: i16,
    }

    const _: () = assert!(size_of::<VtMode>() == 8);

    const POLLIN: i16 = 0x0001;
    const POLLERR: i16 = 0x0008;
    const POLLHUP: i16 = 0x0010;

    #[repr(C)]
    struct PollFd {
        fd: c_int,
        events: i16,
        revents: i16,
    }

    pub(super) fn poll_readable(fds: &[RawFd]) -> Result<Vec<bool>, KmsError> {
        if fds.is_empty() || fds.len() > MAX_POLL_FDS {
            return Err(KmsError::Signal {
                detail: format!(
                    "poll needs 1..={MAX_POLL_FDS} descriptors, got {}",
                    fds.len()
                ),
            });
        }
        let mut pfds: Vec<PollFd> = fds
            .iter()
            .map(|&fd| PollFd {
                fd,
                events: POLLIN,
                revents: 0,
            })
            .collect();
        // SAFETY: `pfds` is a live array of `pfds.len()` poll descriptors.
        let rc = unsafe {
            poll(
                pfds.as_mut_ptr(),
                pfds.len() as c_ulong,
                crate::sbc_session::RUN_POLL_TIMEOUT_MS,
            )
        };
        if rc < 0 {
            let err = std::io::Error::last_os_error();
            if err.kind() == std::io::ErrorKind::Interrupted {
                return Ok(vec![false; fds.len()]);
            }
            return Err(KmsError::Signal {
                detail: format!("poll failed: {err}"),
            });
        }
        Ok(pfds
            .iter()
            .map(|p| p.revents & (POLLIN | POLLERR | POLLHUP) != 0)
            .collect())
    }

    unsafe extern "C" {
        fn poll(fds: *mut PollFd, nfds: c_ulong, timeout: c_int) -> c_int;
        fn ioctl(fd: c_int, request: c_ulong, arg: *mut c_void) -> c_int;
        fn sigemptyset(set: *mut SigSet) -> c_int;
        fn sigaddset(set: *mut SigSet, signo: c_int) -> c_int;
        fn sigprocmask(how: c_int, set: *const SigSet, old: *mut SigSet) -> c_int;
        fn signalfd(fd: c_int, mask: *const SigSet, flags: c_int) -> c_int;
        fn kill(pid: c_int, sig: c_int) -> c_int;
        fn sysconf(name: c_int) -> core::ffi::c_long;
    }

    pub(super) fn send_sigterm(pid: u32) -> Result<(), KmsError> {
        let pid = c_int::try_from(pid)
            .ok()
            .filter(|p| *p > 0)
            .ok_or_else(|| KmsError::Signal {
                detail: format!("invalid pid {pid}"),
            })?;
        // SAFETY: `kill` takes plain integers; a positive pid names one process.
        if unsafe { kill(pid, SIGTERM as c_int) } != 0 {
            return Err(KmsError::Signal {
                detail: format!("kill(SIGTERM) failed: {}", os_detail()),
            });
        }
        Ok(())
    }

    pub(super) fn clock_ticks_per_sec() -> u64 {
        const SC_CLK_TCK: c_int = 2;
        // SAFETY: `sysconf` takes a plain integer and reads no memory.
        let ticks = unsafe { sysconf(SC_CLK_TCK) };
        u64::try_from(ticks).unwrap_or(0)
    }

    fn os_detail() -> String {
        std::io::Error::last_os_error().to_string()
    }

    pub(super) struct LinuxSignalFd {
        file: File,
        old_mask: SigSet,
    }

    impl LinuxSignalFd {
        pub(super) fn open() -> Result<Self, KmsError> {
            let mut set = SigSet([0; 128]);
            let mut old = SigSet([0; 128]);
            // SAFETY: `set` is a live, aligned 128-byte buffer that covers glibc `sigset_t`.
            if unsafe { sigemptyset(&mut set) } != 0 {
                return Err(KmsError::Signal {
                    detail: os_detail(),
                });
            }
            for signo in [SIGINT, SIGTERM, SIGUSR1, SIGUSR2] {
                // SAFETY: `set` was initialized by `sigemptyset`; `signo` is a valid signal.
                if unsafe { sigaddset(&mut set, signo as c_int) } != 0 {
                    return Err(KmsError::Signal {
                        detail: os_detail(),
                    });
                }
            }
            // SAFETY: both pointers reference live `SigSet` buffers of `sigset_t` size.
            if unsafe { sigprocmask(SIG_BLOCK, &set, &mut old) } != 0 {
                return Err(KmsError::Signal {
                    detail: os_detail(),
                });
            }
            // SAFETY: `set` is an initialized signal set; `-1` asks for a new descriptor.
            let fd = unsafe { signalfd(-1, &set, O_NONBLOCK | O_CLOEXEC) };
            if fd < 0 {
                let detail = os_detail();
                // SAFETY: `old` holds the mask saved by the `sigprocmask` call above.
                let _ = unsafe { sigprocmask(SIG_SETMASK, &old, core::ptr::null_mut()) };
                return Err(KmsError::Signal { detail });
            }
            // SAFETY: `signalfd` returned a new descriptor that nothing else owns.
            let file = unsafe { File::from_raw_fd(fd) };
            Ok(Self {
                file,
                old_mask: old,
            })
        }

        pub(super) fn raw_fd(&self) -> RawFd {
            self.file.as_raw_fd()
        }

        pub(super) fn read_signals(&mut self) -> Result<Vec<u32>, KmsError> {
            let mut buf = [0u8; MAX_SIGNAL_RECORDS * SIGNALFD_SIGINFO_BYTES];
            let n = match self.file.read(&mut buf) {
                Ok(n) => n,
                Err(e)
                    if matches!(
                        e.kind(),
                        std::io::ErrorKind::WouldBlock | std::io::ErrorKind::Interrupted
                    ) =>
                {
                    0
                }
                Err(e) => {
                    return Err(KmsError::Signal {
                        detail: e.to_string(),
                    });
                }
            };
            if !n.is_multiple_of(SIGNALFD_SIGINFO_BYTES) {
                return Err(KmsError::Signal {
                    detail: format!("partial signalfd record ({n} bytes)"),
                });
            }
            Ok(buf[..n]
                .as_chunks::<SIGNALFD_SIGINFO_BYTES>()
                .0
                .iter()
                .map(|rec| u32::from_ne_bytes([rec[0], rec[1], rec[2], rec[3]]))
                .collect())
        }
    }

    impl Drop for LinuxSignalFd {
        fn drop(&mut self) {
            // SAFETY: `old_mask` holds the mask saved before the session signals were blocked.
            let _ = unsafe { sigprocmask(SIG_SETMASK, &self.old_mask, core::ptr::null_mut()) };
        }
    }

    fn ioctl_ptr<T>(fd: RawFd, req: c_ulong, arg: &mut T) -> c_int {
        // SAFETY: `fd` is an open VT; `arg` is a live value whose layout matches `req`.
        unsafe { ioctl(fd, req, (arg as *mut T).cast()) }
    }

    fn ioctl_val(fd: RawFd, req: c_ulong, value: c_ulong) -> c_int {
        // SAFETY: `fd` is an open VT and `req` takes its argument by value, not as a pointer.
        unsafe { ioctl(fd, req, core::ptr::without_provenance_mut(value as usize)) }
    }

    pub(super) struct LinuxVtGuard {
        file: File,
        saved_kd: c_int,
        saved_kb: c_int,
        saved_vt: VtMode,
        restored: bool,
    }

    impl LinuxVtGuard {
        pub(super) fn open(path: &Path) -> Result<Self, KmsError> {
            let meta = std::fs::symlink_metadata(path).map_err(|e| vt_err(path, e.to_string()))?;
            if meta.file_type().is_symlink() {
                return Err(vt_err(path, "VT path must not be a symlink"));
            }
            let file = OpenOptions::new()
                .read(true)
                .write(true)
                .custom_flags(O_NOCTTY | O_CLOEXEC)
                .open(path)
                .map_err(|e| vt_err(path, e.to_string()))?;
            let fd = file.as_raw_fd();
            let mut saved_kd: c_int = 0;
            let mut saved_kb: c_int = 0;
            let mut saved_vt = VtMode {
                mode: 0,
                waitv: 0,
                relsig: 0,
                acqsig: 0,
                frsig: 0,
            };
            if ioctl_ptr(fd, KDGETMODE, &mut saved_kd) < 0
                || ioctl_ptr(fd, KDGKBMODE, &mut saved_kb) < 0
                || ioctl_ptr(fd, VT_GETMODE, &mut saved_vt) < 0
            {
                return Err(vt_err(path, format!("not a VT: {}", os_detail())));
            }
            let mut guard = Self {
                file,
                saved_kd,
                saved_kb,
                saved_vt,
                restored: false,
            };
            let mut process = VtMode {
                mode: VT_PROCESS,
                waitv: 0,
                relsig: SIGUSR1 as i16,
                acqsig: SIGUSR2 as i16,
                frsig: 0,
            };
            let failed = if ioctl_ptr(fd, VT_SETMODE, &mut process) < 0 {
                Some("VT_SETMODE")
            } else if ioctl_val(fd, KDSETMODE, KD_GRAPHICS) < 0 {
                Some("KDSETMODE")
            } else if ioctl_val(fd, KDSKBMODE, K_OFF) < 0 {
                Some("KDSKBMODE")
            } else {
                None
            };
            if let Some(op) = failed {
                let detail = format!("{op} failed: {}", os_detail());
                guard.restore();
                return Err(vt_err(path, detail));
            }
            Ok(guard)
        }

        pub(super) fn reldisp(&self, value: c_ulong, op: &str) -> Result<(), KmsError> {
            if ioctl_val(self.file.as_raw_fd(), VT_RELDISP, value) < 0 {
                return Err(KmsError::Vt {
                    path: String::new(),
                    detail: format!("{op} failed: {}", os_detail()),
                });
            }
            Ok(())
        }

        pub(super) fn restore(&mut self) {
            if self.restored {
                return;
            }
            self.restored = true;
            let fd = self.file.as_raw_fd();
            let _ = ioctl_val(fd, KDSKBMODE, self.saved_kb as c_ulong);
            let _ = ioctl_val(fd, KDSETMODE, self.saved_kd as c_ulong);
            let mut vt = self.saved_vt;
            let _ = ioctl_ptr(fd, VT_SETMODE, &mut vt);
        }
    }

    impl Drop for LinuxVtGuard {
        fn drop(&mut self) {
            self.restore();
        }
    }
}
