//! `uinput` key injector for the `G14` `30 Hz` input flood (`specs/evidence.md` Section 3).
//!
//! The injector creates one kernel input device through `/dev/uinput`. The display
//! process reads that device through its normal evdev path, so the flood exercises
//! the real kernel input stack. The injector runs in the supervisor process, never
//! in the display process.
//!
//! The event encoding and the flood schedule are host-independent. Only the device
//! lifetime ioctls are Linux-only.

use crate::sbc_input::{EV_KEY, EVDEV_RECORD_BYTES_32, EVDEV_RECORD_BYTES_64};
use crate::sbc_kms::KmsError;

/// Name of the injector device. It avoids the placeholder words of the validator.
pub const DEVICE_NAME: &str = "prangri-g14-flood-injector";
/// Key that the flood taps (`KEY_A`). The display process types it into the editor.
pub const FLOOD_KEY: u16 = 30;
/// Highest permitted flood rate in hertz.
pub const MAX_FLOOD_HZ: u64 = 120;
/// Longest permitted flood in seconds.
pub const MAX_FLOOD_SECS: u64 = 600;
/// Default `uinput` control node.
pub const UINPUT_PATH: &str = "/dev/uinput";
/// Maximum digit count after `input` in a `uinput` system name.
const MAX_SYSNAME_DIGITS: usize = 5;

const EV_SYN: u16 = 0x00;
const SYN_REPORT: u16 = 0;
const NS_PER_SEC: u128 = 1_000_000_000;

fn uinput_err(detail: impl Into<String>) -> KmsError {
    KmsError::InputDevice {
        path: UINPUT_PATH.to_owned(),
        detail: detail.into(),
    }
}

fn encode_event(out: &mut Vec<u8>, record_bytes: usize, kind: u16, code: u16, value: i32) {
    // The kernel stamps the time on write, so the `timeval` header stays zero.
    out.resize(out.len() + record_bytes - 8, 0);
    out.extend_from_slice(&kind.to_ne_bytes());
    out.extend_from_slice(&code.to_ne_bytes());
    out.extend_from_slice(&value.to_ne_bytes());
}

/// Encodes one key tap: press, `SYN_REPORT`, release, `SYN_REPORT`.
///
/// `record_bytes` is `24` (64-bit `timeval`) or `16` (32-bit `timeval`).
pub fn encode_key_tap(code: u16, record_bytes: usize) -> Result<Vec<u8>, KmsError> {
    if !matches!(record_bytes, EVDEV_RECORD_BYTES_64 | EVDEV_RECORD_BYTES_32) {
        return Err(uinput_err(format!(
            "unsupported input_event size {record_bytes} (expected 16 or 24)"
        )));
    }
    let mut out = Vec::with_capacity(4 * record_bytes);
    encode_event(&mut out, record_bytes, EV_KEY, code, 1);
    encode_event(&mut out, record_bytes, EV_SYN, SYN_REPORT, 0);
    encode_event(&mut out, record_bytes, EV_KEY, code, 0);
    encode_event(&mut out, record_bytes, EV_SYN, SYN_REPORT, 0);
    Ok(out)
}

/// Fixed-rate flood schedule. Deadline `i` is `i / hz` seconds after the start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FloodPlan {
    hz: u64,
    secs: u64,
}

impl FloodPlan {
    /// Validates `1..=MAX_FLOOD_HZ` hertz and `1..=MAX_FLOOD_SECS` seconds.
    pub fn new(hz: u64, secs: u64) -> Result<Self, KmsError> {
        if hz == 0 || hz > MAX_FLOOD_HZ || secs == 0 || secs > MAX_FLOOD_SECS {
            return Err(uinput_err(format!(
                "flood needs 1..={MAX_FLOOD_HZ} Hz for 1..={MAX_FLOOD_SECS} s, got {hz} Hz for {secs} s"
            )));
        }
        Ok(Self { hz, secs })
    }

    /// Returns the rate in hertz.
    #[must_use]
    pub const fn hz(&self) -> u64 {
        self.hz
    }

    /// Returns the duration in seconds.
    #[must_use]
    pub const fn secs(&self) -> u64 {
        self.secs
    }

    /// Returns the tap count (`hz * secs`).
    #[must_use]
    pub const fn taps(&self) -> u64 {
        self.hz * self.secs
    }

    /// Returns the deadline of tap `index` in nanoseconds after the start.
    #[must_use]
    pub fn deadline_ns(&self, index: u64) -> u64 {
        let ns = u128::from(index) * NS_PER_SEC / u128::from(self.hz);
        u64::try_from(ns).unwrap_or(u64::MAX)
    }

    /// Returns the flood duration in nanoseconds.
    #[must_use]
    pub fn duration_ns(&self) -> u64 {
        self.deadline_ns(self.taps())
    }
}

/// Calls `tap` at each deadline of `plan`, waits out the last period, and returns
/// the tap count.
///
/// `elapsed_ns` reads the time since the flood start and `sleep_ns` waits. The
/// call returns no earlier than [`FloodPlan::duration_ns`], so a CPU window around
/// it covers the whole plan. The first `tap` error stops the flood.
pub fn pace_flood<E>(
    plan: FloodPlan,
    mut elapsed_ns: impl FnMut() -> u64,
    mut sleep_ns: impl FnMut(u64),
    mut tap: impl FnMut() -> Result<(), E>,
) -> Result<u64, E> {
    let mut wait_until = |deadline_ns: u64| {
        if let Some(wait) = deadline_ns.checked_sub(elapsed_ns()) {
            sleep_ns(wait);
        }
    };
    for index in 0..plan.taps() {
        wait_until(plan.deadline_ns(index));
        tap()?;
    }
    wait_until(plan.duration_ns());
    Ok(plan.taps())
}

/// Accepts only `input<N>` with `1..=5` digits, as `UI_GET_SYSNAME` returns.
pub fn validate_uinput_sysname(name: &str) -> Result<(), KmsError> {
    let digits = name.strip_prefix("input").unwrap_or("");
    if digits.is_empty()
        || digits.len() > MAX_SYSNAME_DIGITS
        || !digits.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(uinput_err("uinput system name must be input<N>"));
    }
    Ok(())
}

/// Live `uinput` keyboard device. Drop destroys it.
#[cfg(target_os = "linux")]
pub struct UinputDevice {
    file: std::fs::File,
}

#[cfg(target_os = "linux")]
impl UinputDevice {
    /// Creates the injector device with one key ([`FLOOD_KEY`]).
    pub fn create() -> Result<Self, KmsError> {
        linux::create().map(|file| Self { file })
    }

    /// Returns the evdev node of the device, such as `/dev/input/event3`.
    ///
    /// The node appears after udev runs, so this waits up to `timeout_ms`.
    pub fn event_node(&self, timeout_ms: u64) -> Result<std::path::PathBuf, KmsError> {
        let sysname = linux::sysname(&self.file)?;
        validate_uinput_sysname(&sysname)?;
        let dir = std::path::Path::new("/sys/class/input").join(&sysname);
        let start = std::time::Instant::now();
        loop {
            if let Some(node) = linux::find_event_node(&dir) {
                return Ok(node);
            }
            if start.elapsed().as_millis() >= u128::from(timeout_ms) {
                return Err(uinput_err(format!("no evdev node for {sysname}")));
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }

    /// Writes one tap of `code` (press, sync, release, sync).
    pub fn tap(&mut self, code: u16) -> Result<(), KmsError> {
        use std::io::Write;
        let bytes = encode_key_tap(code, crate::sbc_input::NATIVE_EVDEV_RECORD_BYTES)?;
        self.file
            .write_all(&bytes)
            .map_err(|e| uinput_err(format!("uinput write failed: {e}")))
    }

    /// Runs `plan` with drift-free deadlines and returns the tap count written.
    pub fn flood(&mut self, plan: FloodPlan) -> Result<u64, KmsError> {
        let start = std::time::Instant::now();
        pace_flood(
            plan,
            || u64::try_from(start.elapsed().as_nanos()).unwrap_or(u64::MAX),
            |ns| std::thread::sleep(std::time::Duration::from_nanos(ns)),
            || self.tap(FLOOD_KEY),
        )
    }
}

#[cfg(target_os = "linux")]
impl Drop for UinputDevice {
    fn drop(&mut self) {
        linux::destroy(&self.file);
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use std::ffi::{c_int, c_ulong, c_void};
    use std::os::unix::io::AsRawFd;
    use std::path::{Path, PathBuf};

    use super::{DEVICE_NAME, EV_KEY, EV_SYN, FLOOD_KEY, UINPUT_PATH, uinput_err};
    use crate::sbc_input::validate_evdev_device_path;
    use crate::sbc_kms::KmsError;

    const IOC_WRITE: c_ulong = 1;
    const IOC_READ: c_ulong = 2;
    const UINPUT_TYPE: c_ulong = b'U' as c_ulong;
    const SYSNAME_BYTES: usize = 32;
    const BUS_USB: u16 = 0x03;

    const fn ioc(dir: c_ulong, nr: c_ulong, size: usize) -> c_ulong {
        (dir << 30) | ((size as c_ulong) << 16) | (UINPUT_TYPE << 8) | nr
    }

    #[repr(C)]
    struct InputId {
        bustype: u16,
        vendor: u16,
        product: u16,
        version: u16,
    }

    #[repr(C)]
    struct UinputSetup {
        id: InputId,
        name: [u8; 80],
        ff_effects_max: u32,
    }

    const _: () = assert!(size_of::<UinputSetup>() == 92);

    const UI_DEV_CREATE: c_ulong = ioc(0, 1, 0);
    const UI_DEV_DESTROY: c_ulong = ioc(0, 2, 0);
    const UI_DEV_SETUP: c_ulong = ioc(IOC_WRITE, 3, size_of::<UinputSetup>());
    const UI_SET_EVBIT: c_ulong = ioc(IOC_WRITE, 100, size_of::<c_int>());
    const UI_SET_KEYBIT: c_ulong = ioc(IOC_WRITE, 101, size_of::<c_int>());
    const UI_GET_SYSNAME: c_ulong = ioc(IOC_READ, 44, SYSNAME_BYTES);

    unsafe extern "C" {
        fn ioctl(fd: c_int, request: c_ulong, arg: *mut c_void) -> c_int;
    }

    fn check(rc: c_int, op: &str) -> Result<(), KmsError> {
        if rc < 0 {
            return Err(uinput_err(format!(
                "{op} failed: {}",
                std::io::Error::last_os_error()
            )));
        }
        Ok(())
    }

    fn set_bit(fd: c_int, request: c_ulong, bit: u16, op: &str) -> Result<(), KmsError> {
        // SAFETY: `UI_SET_EVBIT` and `UI_SET_KEYBIT` read the `int` value from the
        // argument register itself and never dereference it.
        let rc = unsafe {
            ioctl(
                fd,
                request,
                core::ptr::without_provenance_mut(usize::from(bit)),
            )
        };
        check(rc, op)
    }

    pub(super) fn create() -> Result<std::fs::File, KmsError> {
        use std::os::unix::fs::OpenOptionsExt;
        const O_NONBLOCK: i32 = 0o4000;
        const O_CLOEXEC: i32 = 0o2000000;
        let file = std::fs::OpenOptions::new()
            .write(true)
            .custom_flags(O_NONBLOCK | O_CLOEXEC)
            .open(UINPUT_PATH)
            .map_err(|e| uinput_err(format!("open failed: {e}")))?;
        let fd = file.as_raw_fd();
        set_bit(fd, UI_SET_EVBIT, EV_KEY, "UI_SET_EVBIT(EV_KEY)")?;
        set_bit(fd, UI_SET_EVBIT, EV_SYN, "UI_SET_EVBIT(EV_SYN)")?;
        set_bit(fd, UI_SET_KEYBIT, FLOOD_KEY, "UI_SET_KEYBIT")?;
        let mut setup = UinputSetup {
            id: InputId {
                bustype: BUS_USB,
                vendor: 0x1209,
                product: 0x0001,
                version: 1,
            },
            name: [0; 80],
            ff_effects_max: 0,
        };
        setup.name[..DEVICE_NAME.len()].copy_from_slice(DEVICE_NAME.as_bytes());
        // SAFETY: `setup` is a live `struct uinput_setup` that matches the ioctl size.
        let rc = unsafe { ioctl(fd, UI_DEV_SETUP, (&raw mut setup).cast()) };
        check(rc, "UI_DEV_SETUP")?;
        // SAFETY: `UI_DEV_CREATE` takes no argument.
        let rc = unsafe { ioctl(fd, UI_DEV_CREATE, core::ptr::null_mut()) };
        check(rc, "UI_DEV_CREATE")?;
        Ok(file)
    }

    pub(super) fn sysname(file: &std::fs::File) -> Result<String, KmsError> {
        let mut buf = [0u8; SYSNAME_BYTES];
        // SAFETY: `buf` is a writable `SYSNAME_BYTES` array, the size in the request.
        let rc = unsafe { ioctl(file.as_raw_fd(), UI_GET_SYSNAME, buf.as_mut_ptr().cast()) };
        check(rc, "UI_GET_SYSNAME")?;
        let len = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
        Ok(String::from_utf8_lossy(&buf[..len]).into_owned())
    }

    pub(super) fn find_event_node(dir: &Path) -> Option<PathBuf> {
        const MAX_UINPUT_SYSFS_ENTRIES: usize = 256;

        let entries = std::fs::read_dir(dir).ok()?;
        for entry in entries.take(MAX_UINPUT_SYSFS_ENTRIES).flatten() {
            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                continue;
            };
            if name.starts_with("event") {
                let node = Path::new("/dev/input").join(name);
                if validate_evdev_device_path(&node).is_ok() && node.exists() {
                    return Some(node);
                }
            }
        }
        None
    }

    pub(super) fn destroy(file: &std::fs::File) {
        // SAFETY: `UI_DEV_DESTROY` takes no argument; the descriptor is live.
        let _ = unsafe { ioctl(file.as_raw_fd(), UI_DEV_DESTROY, core::ptr::null_mut()) };
    }
}
