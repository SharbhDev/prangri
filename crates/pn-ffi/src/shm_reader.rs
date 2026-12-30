//! Opt-in `PROT_READ` shared-memory viewport leaf for `pn-ffi --features shm-reader`.
//!
//! This module is the only place where Prangri maps a named POSIX shared-memory
//! segment (`shm_open` plus `mmap(PROT_READ, MAP_SHARED)`) on Linux and macOS.
//! It feeds `pn_platform::PackedViewportReader`, which stays `#![forbid(unsafe_code)]`.
//!
//! Segment layout: one `SrxPackedViewportHeaderPod` (`40` bytes) followed by the
//! payload bytes. The header `generation` word is the seqlock counter. A writer
//! stores an odd value, writes the header and payload, then stores the next even
//! value with `Release` ordering. All shared accesses use atomic loads and stores,
//! so a torn snapshot is detected, never undefined behavior.

use core::ffi::{c_char, c_int, c_void};
use core::fmt;
use core::mem::{offset_of, size_of};
use core::sync::atomic::{AtomicU8, AtomicU64, Ordering, fence};
use std::ffi::CString;
use std::fs::File;
use std::os::fd::{FromRawFd, IntoRawFd};

use pn_platform::{
    MAX_VIEWPORT_PAYLOAD_BYTES, PACKED_VIEWPORT_MAGIC, PACKED_VIEWPORT_VERSION,
    PackedViewportFrameV1, PackedViewportReader, ShmError, viewport_fnv1a64,
};

use crate::SrxPackedViewportHeaderPod;

/// Byte size of the segment header (`SrxPackedViewportHeaderPod`).
pub const SHM_HEADER_BYTES: usize = size_of::<SrxPackedViewportHeaderPod>();

/// Page rounding slack. macOS rounds shared-memory objects up to the page size (`16 KiB` on Apple silicon).
const SHM_PAGE_SLACK_BYTES: usize = 64 * 1024;

/// Maximum accepted segment size: header plus the `4 MiB` payload cap, rounded up to `64 KiB`.
pub const MAX_SHM_SEGMENT_BYTES: usize = (SHM_HEADER_BYTES + MAX_VIEWPORT_PAYLOAD_BYTES)
    .div_ceil(SHM_PAGE_SLACK_BYTES)
    * SHM_PAGE_SLACK_BYTES;

/// Maximum segment name length in bytes, including the leading `/` (macOS `PSHMNAMLEN = 31`).
pub const MAX_SHM_NAME_BYTES: usize = 31;

const HEADER_WORDS: usize = SHM_HEADER_BYTES / 8;
const GENERATION_WORD: usize = offset_of!(SrxPackedViewportHeaderPod, generation) / 8;

const _: () = {
    assert!(SHM_HEADER_BYTES == 40);
    assert!(SHM_HEADER_BYTES.is_multiple_of(8));
    assert!(offset_of!(SrxPackedViewportHeaderPod, generation) == 16);
    assert!(offset_of!(SrxPackedViewportHeaderPod, payload_len) == 24);
    assert!(offset_of!(SrxPackedViewportHeaderPod, fnv1a64) == 32);
};

/// Fail-closed errors returned by the shared-memory leaf.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShmMapError {
    /// Segment name is not `/` followed by `1..=30` bytes of `[A-Za-z0-9._-]`,
    /// or contains a leading/trailing `.` or `..` traversal sequence.
    InvalidName,
    /// Segment or payload size is zero, too small, or above [`MAX_SHM_SEGMENT_BYTES`].
    SizeMismatch,
    /// An OS call failed with the given `errno`.
    Os { op: &'static str, errno: i32 },
    /// The seqlock reader rejected the snapshot.
    Read(ShmError),
}

impl fmt::Display for ShmMapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidName => f.write_str("invalid shared-memory segment name"),
            Self::SizeMismatch => f.write_str("shared-memory segment size is out of bounds"),
            Self::Os { op, errno } => write!(f, "{op} failed with errno {errno}"),
            Self::Read(err) => write!(f, "shared-memory read rejected: {err}"),
        }
    }
}

impl core::error::Error for ShmMapError {}

impl From<ShmError> for ShmMapError {
    fn from(err: ShmError) -> Self {
        Self::Read(err)
    }
}

/// Validates a portable POSIX shared-memory name and returns it as a C string.
pub fn validate_shm_name(name: &str) -> Result<CString, ShmMapError> {
    let bytes = name.as_bytes();
    let Some((&b'/', rest)) = bytes.split_first() else {
        return Err(ShmMapError::InvalidName);
    };
    if rest.is_empty()
        || bytes.len() > MAX_SHM_NAME_BYTES
        || rest.starts_with(b".")
        || rest.ends_with(b".")
        || rest.windows(2).any(|w| w == b"..")
        || !rest
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    {
        return Err(ShmMapError::InvalidName);
    }
    CString::new(bytes).map_err(|_| ShmMapError::InvalidName)
}

mod sys {
    use super::{c_char, c_int, c_void};

    pub const O_RDONLY: c_int = 0;
    pub const O_RDWR: c_int = 2;
    #[cfg(target_os = "linux")]
    pub const O_CREAT: c_int = 0o100;
    #[cfg(target_os = "linux")]
    pub const O_EXCL: c_int = 0o200;
    #[cfg(target_os = "macos")]
    pub const O_CREAT: c_int = 0x0200;
    #[cfg(target_os = "macos")]
    pub const O_EXCL: c_int = 0x0800;
    pub const PROT_READ: c_int = 1;
    pub const PROT_WRITE: c_int = 2;
    pub const MAP_SHARED: c_int = 1;
    pub const MODE_OWNER_RW: u32 = 0o600;

    unsafe extern "C" {
        // glibc declares `shm_open(const char *, int, mode_t)` without varargs.
        #[cfg(target_os = "linux")]
        pub fn shm_open(name: *const c_char, oflag: c_int, mode: u32) -> c_int;
        // Darwin declares `shm_open(const char *, int, ...)`; arm64 passes varargs on the stack.
        #[cfg(target_os = "macos")]
        pub fn shm_open(name: *const c_char, oflag: c_int, ...) -> c_int;
        pub fn shm_unlink(name: *const c_char) -> c_int;
        pub fn mmap(
            addr: *mut c_void,
            len: usize,
            prot: c_int,
            flags: c_int,
            fd: c_int,
            offset: i64,
        ) -> *mut c_void;
        pub fn munmap(addr: *mut c_void, len: usize) -> c_int;
    }
}

fn last_errno(op: &'static str) -> ShmMapError {
    ShmMapError::Os {
        op,
        errno: std::io::Error::last_os_error().raw_os_error().unwrap_or(0),
    }
}

fn shm_open_file(name: &CString, oflag: c_int) -> Result<File, ShmMapError> {
    // SAFETY: `name` is a NUL-terminated C string that outlives the call. The mode
    // argument is passed as `u32`, which matches `mode_t` on Linux and the promoted
    // vararg type on macOS.
    let fd = unsafe { sys::shm_open(name.as_ptr(), oflag, sys::MODE_OWNER_RW) };
    if fd < 0 {
        return Err(last_errno("shm_open"));
    }
    // SAFETY: `fd` is a fresh descriptor returned by `shm_open`; `File` takes sole ownership.
    Ok(unsafe { File::from_raw_fd(fd) })
}

/// Owned `MAP_SHARED` mapping that unmaps on drop.
struct Mapping {
    base: *mut u8,
    len: usize,
}

impl Mapping {
    fn new(file: File, len: usize, prot: c_int) -> Result<Self, ShmMapError> {
        if !(SHM_HEADER_BYTES + 1..=MAX_SHM_SEGMENT_BYTES).contains(&len) {
            return Err(ShmMapError::SizeMismatch);
        }
        let fd = file.into_raw_fd();
        // SAFETY: `fd` is a valid shared-memory descriptor and `len` is non-zero and
        // bounded. The kernel picks the address, so no existing mapping is replaced.
        let addr = unsafe { sys::mmap(core::ptr::null_mut(), len, prot, sys::MAP_SHARED, fd, 0) };
        let mapped = if addr as isize == -1 {
            Err(last_errno("mmap"))
        } else {
            Ok(Self {
                base: addr.cast::<u8>(),
                len,
            })
        };
        // SAFETY: Reclaim the descriptor so it closes; the mapping stays valid after close.
        drop(unsafe { File::from_raw_fd(fd) });
        mapped
    }

    fn header_word(&self, index: usize) -> &AtomicU64 {
        debug_assert!(index < HEADER_WORDS);
        // SAFETY: `base` is page-aligned and the mapping holds at least `SHM_HEADER_BYTES`,
        // so word `index < 5` is in bounds and 8-byte aligned. Every process accesses
        // these words only through atomics.
        //
        // A reader maps the segment `PROT_READ`. On read-only memory, Rust guarantees only
        // `Relaxed` loads, up to 8 bytes on `x86_64` and `aarch64` (4 bytes on 32-bit
        // targets, so the guarantee does not cover these words there). `read_frame` thus
        // loads with `Relaxed` and takes its ordering from two `fence(Acquire)` calls:
        //
        // 1. `gen_before` load, fence, data loads. If `gen_before` reads an even value that
        //    the writer stored with `Release`, that store synchronizes with the fence. So
        //    all writes of that frame happen before the data loads.
        // 2. Data loads, fence, `gen_after` load. If a data load reads a value from a later
        //    frame, the writer's `fence(Release)` after its odd store synchronizes with
        //    this fence. So `gen_after` reads that odd value or a newer one, differs from
        //    `gen_before`, and the reader rejects the sample.
        unsafe { AtomicU64::from_ptr(self.base.add(index * 8).cast::<u64>()) }
    }

    fn payload(&self) -> &[AtomicU8] {
        // SAFETY: Bytes `SHM_HEADER_BYTES..len` lie inside the live mapping. `AtomicU8`
        // has the layout of `u8`, and all shared accesses use atomic operations. A reader
        // loads these bytes only with `Relaxed`, which is sound on read-only memory.
        unsafe {
            core::slice::from_raw_parts(
                self.base.add(SHM_HEADER_BYTES).cast::<AtomicU8>(),
                self.len - SHM_HEADER_BYTES,
            )
        }
    }
}

impl Drop for Mapping {
    fn drop(&mut self) {
        // SAFETY: `base` and `len` come from one successful `mmap`, and no borrow
        // outlives `self`, so the region has no remaining users.
        let _ = unsafe { sys::munmap(self.base.cast::<c_void>(), self.len) };
    }
}

// SAFETY: The mapping is process-shared memory accessed only through atomics; the
// raw pointer has no thread affinity.
unsafe impl Send for Mapping {}

fn split_words(words: [u64; HEADER_WORDS]) -> SrxPackedViewportHeaderPod {
    let mut raw = [0u8; SHM_HEADER_BYTES];
    for (chunk, word) in raw.as_chunks_mut::<8>().0.iter_mut().zip(words) {
        *chunk = word.to_ne_bytes();
    }
    let u16_at = |o: usize| u16::from_ne_bytes([raw[o], raw[o + 1]]);
    let u32_at = |o: usize| u32::from_ne_bytes([raw[o], raw[o + 1], raw[o + 2], raw[o + 3]]);
    let u64_at = |o: usize| words[o / 8];
    SrxPackedViewportHeaderPod {
        magic: u32_at(0),
        version: u16_at(4),
        cols: u16_at(6),
        rows: u16_at(8),
        pad0: u16_at(10),
        pad1: u32_at(12),
        generation: u64_at(16),
        payload_len: u64_at(24),
        fnv1a64: u64_at(32),
    }
}

fn join_words(h: &SrxPackedViewportHeaderPod) -> [u64; HEADER_WORDS] {
    let mut raw = [0u8; SHM_HEADER_BYTES];
    raw[0..4].copy_from_slice(&h.magic.to_ne_bytes());
    raw[4..6].copy_from_slice(&h.version.to_ne_bytes());
    raw[6..8].copy_from_slice(&h.cols.to_ne_bytes());
    raw[8..10].copy_from_slice(&h.rows.to_ne_bytes());
    raw[10..12].copy_from_slice(&h.pad0.to_ne_bytes());
    raw[12..16].copy_from_slice(&h.pad1.to_ne_bytes());
    raw[16..24].copy_from_slice(&h.generation.to_ne_bytes());
    raw[24..32].copy_from_slice(&h.payload_len.to_ne_bytes());
    raw[32..40].copy_from_slice(&h.fnv1a64.to_ne_bytes());
    let mut words = [0u64; HEADER_WORDS];
    for (word, chunk) in words.iter_mut().zip(raw.as_chunks::<8>().0) {
        *word = u64::from_ne_bytes(*chunk);
    }
    words
}

/// Read-only (`PROT_READ`) view of a named viewport segment that feeds [`PackedViewportReader`].
pub struct ShmViewportReader {
    map: Mapping,
    reader: PackedViewportReader,
}

impl fmt::Debug for ShmViewportReader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ShmViewportReader")
            .field("segment_bytes", &self.map.len)
            .field("reader", &self.reader)
            .finish()
    }
}

impl ShmViewportReader {
    /// Opens `name` with `O_RDONLY` and maps it `PROT_READ`, `MAP_SHARED`.
    pub fn open(name: &str) -> Result<Self, ShmMapError> {
        let c_name = validate_shm_name(name)?;
        let file = shm_open_file(&c_name, sys::O_RDONLY)?;
        let len = file
            .metadata()
            .map_err(|e| ShmMapError::Os {
                op: "fstat",
                errno: e.raw_os_error().unwrap_or(0),
            })?
            .len();
        let len = usize::try_from(len).map_err(|_| ShmMapError::SizeMismatch)?;
        let map = Mapping::new(file, len, sys::PROT_READ)?;
        Ok(Self {
            map,
            reader: PackedViewportReader::new(),
        })
    }

    /// Returns the mapped segment size in bytes.
    #[must_use]
    pub fn segment_bytes(&self) -> usize {
        self.map.len
    }

    /// Returns the payload capacity, capped at [`MAX_VIEWPORT_PAYLOAD_BYTES`].
    #[must_use]
    pub fn payload_capacity(&self) -> usize {
        (self.map.len - SHM_HEADER_BYTES).min(MAX_VIEWPORT_PAYLOAD_BYTES)
    }

    /// Borrows the wrapped seqlock reader.
    #[must_use]
    pub fn inner(&self) -> &PackedViewportReader {
        &self.reader
    }

    /// Samples the segment through the seqlock and returns the verified frame.
    ///
    /// A stable header that declares a payload above the mapped capacity returns
    /// [`ShmMapError::SizeMismatch`] and never reads outside the mapping.
    pub fn read_frame(&mut self) -> Result<&PackedViewportFrameV1, ShmMapError> {
        let capacity = self.payload_capacity();
        let map = &self.map;
        let mut stable_oversize = false;
        let result = self.reader.read_consistent(capacity, |_| {
            // `Relaxed` loads ordered by fences: see the SAFETY comment in `header_word`.
            let gen_before = map.header_word(GENERATION_WORD).load(Ordering::Relaxed);
            fence(Ordering::Acquire);
            if gen_before == 0 || !gen_before.is_multiple_of(2) {
                return (
                    gen_before,
                    gen_before,
                    PackedViewportFrameV1 {
                        magic: 0,
                        version: 0,
                        generation: gen_before,
                        cols: 0,
                        rows: 0,
                        payload: Vec::new(),
                        fnv1a64: 0,
                    },
                );
            }
            let mut words = [0u64; HEADER_WORDS];
            for (i, word) in words.iter_mut().enumerate() {
                *word = map.header_word(i).load(Ordering::Relaxed);
            }
            let header = split_words(words);
            let declared = usize::try_from(header.payload_len).unwrap_or(usize::MAX);
            let oversize = declared > capacity;
            let len = if oversize { 0 } else { declared };
            let payload: Vec<u8> = map.payload()[..len]
                .iter()
                .map(|b| b.load(Ordering::Relaxed))
                .collect();
            fence(Ordering::Acquire);
            let gen_after = map.header_word(GENERATION_WORD).load(Ordering::Relaxed);
            let mut gen_before = gen_before;
            if oversize {
                if gen_before == gen_after && gen_before != 0 && gen_before.is_multiple_of(2) {
                    stable_oversize = true;
                }
                // Mark the sample torn so the reader never accepts a truncated payload.
                gen_before = 1;
            }
            let frame = PackedViewportFrameV1 {
                magic: header.magic,
                version: header.version,
                generation: header.generation,
                cols: header.cols,
                rows: header.rows,
                payload,
                fnv1a64: header.fnv1a64,
            };
            (gen_before, gen_after, frame)
        });
        match result {
            Err(ShmError::SeqlockExhausted { .. }) if stable_oversize => {
                Err(ShmMapError::SizeMismatch)
            }
            other => other.map_err(ShmMapError::Read),
        }
    }
}

/// Writer half of a viewport segment, owned by the publisher process.
///
/// The writer creates the segment with `O_CREAT | O_EXCL` and mode `0600`, maps it
/// `PROT_READ | PROT_WRITE`, and unlinks the name on drop. Sharbh hosts and the
/// contract tests use it to publish frames.
pub struct ShmViewportWriter {
    map: Mapping,
    name: CString,
    seq: u64,
}

impl fmt::Debug for ShmViewportWriter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ShmViewportWriter")
            .field("name", &self.name)
            .field("segment_bytes", &self.map.len)
            .field("seq", &self.seq)
            .finish()
    }
}

impl ShmViewportWriter {
    /// Creates a segment for `payload_capacity` bytes (`1..=MAX_VIEWPORT_PAYLOAD_BYTES`).
    pub fn create(name: &str, payload_capacity: usize) -> Result<Self, ShmMapError> {
        if payload_capacity == 0 || payload_capacity > MAX_VIEWPORT_PAYLOAD_BYTES {
            return Err(ShmMapError::SizeMismatch);
        }
        let mut handle = Self::create_segment_unchecked(name, SHM_HEADER_BYTES + payload_capacity)?;
        let map = handle.map.take().ok_or(ShmMapError::SizeMismatch)?;
        // Move name ownership from the handle to the writer, so only the writer unlinks.
        let name = core::mem::take(&mut handle.name);
        Ok(Self { map, name, seq: 0 })
    }

    /// Creates a segment of `segment_bytes` without capacity checks and without mapping it.
    ///
    /// Contract tests use this hook to stage undersized or oversized segments.
    /// The returned handle unlinks the name on drop.
    pub fn create_segment_unchecked(
        name: &str,
        segment_bytes: usize,
    ) -> Result<SegmentHandle, ShmMapError> {
        let c_name = validate_shm_name(name)?;
        let file = shm_open_file(&c_name, sys::O_RDWR | sys::O_CREAT | sys::O_EXCL)?;
        let mut handle = SegmentHandle {
            map: None,
            name: c_name,
        };
        if segment_bytes > 0 {
            file.set_len(segment_bytes as u64)
                .map_err(|e| ShmMapError::Os {
                    op: "ftruncate",
                    errno: e.raw_os_error().unwrap_or(0),
                })?;
        }
        let rw = sys::PROT_READ | sys::PROT_WRITE;
        let actual = file
            .metadata()
            .ok()
            .and_then(|m| usize::try_from(m.len()).ok())
            .unwrap_or(segment_bytes);
        handle.map = Mapping::new(file, actual, rw).ok();
        Ok(handle)
    }

    fn payload_capacity(&self) -> usize {
        (self.map.len - SHM_HEADER_BYTES).min(MAX_VIEWPORT_PAYLOAD_BYTES)
    }

    /// Builds the header before the seqlock opens. The checksum reads every payload byte,
    /// so it must not lengthen the odd window that readers reject.
    /// `generation` stays zero because `store_frame` never writes that word.
    fn frame_header(cols: u16, rows: u16, payload: &[u8]) -> SrxPackedViewportHeaderPod {
        SrxPackedViewportHeaderPod {
            magic: PACKED_VIEWPORT_MAGIC,
            version: PACKED_VIEWPORT_VERSION,
            cols,
            rows,
            pad0: 0,
            pad1: 0,
            generation: 0,
            payload_len: payload.len() as u64,
            fnv1a64: viewport_fnv1a64(cols, rows, payload),
        }
    }

    /// Stores every header word except `generation`, then the `written` payload bytes.
    fn store_frame(&self, header: &SrxPackedViewportHeaderPod, written: &[u8]) {
        let words = join_words(header);
        for (i, word) in words.iter().enumerate() {
            if i != GENERATION_WORD {
                self.map.header_word(i).store(*word, Ordering::Relaxed);
            }
        }
        for (dst, &src) in self.map.payload().iter().zip(written) {
            dst.store(src, Ordering::Relaxed);
        }
    }

    fn begin(&mut self) -> Result<u64, ShmMapError> {
        let odd = if self.seq.is_multiple_of(2) {
            self.seq
                .checked_add(1)
                .ok_or(ShmMapError::Read(ShmError::SeqlockExhausted { retries: 0 }))?
        } else {
            self.seq
        };
        self.map
            .header_word(GENERATION_WORD)
            .store(odd, Ordering::Relaxed);
        fence(Ordering::Release);
        self.seq = odd;
        Ok(odd)
    }

    /// Publishes one frame and returns its even generation.
    pub fn publish(&mut self, cols: u16, rows: u16, payload: &[u8]) -> Result<u64, ShmMapError> {
        if payload.len() > self.payload_capacity() {
            return Err(ShmMapError::SizeMismatch);
        }
        let odd = if self.seq.is_multiple_of(2) {
            self.seq.checked_add(1)
        } else {
            Some(self.seq)
        };
        let Some((odd, even)) = odd.and_then(|o| o.checked_add(1).map(|e| (o, e))) else {
            return Err(ShmMapError::Read(ShmError::SeqlockExhausted { retries: 0 }));
        };
        let header = Self::frame_header(cols, rows, payload);
        self.map
            .header_word(GENERATION_WORD)
            .store(odd, Ordering::Relaxed);
        fence(Ordering::Release);
        self.seq = odd;
        self.store_frame(&header, payload);
        self.map
            .header_word(GENERATION_WORD)
            .store(even, Ordering::Release);
        self.seq = even;
        Ok(even)
    }

    /// Starts a frame, writes only `written` payload bytes, and leaves the seqlock odd.
    ///
    /// Contract tests use this hook to simulate a writer that stops mid-frame.
    pub fn begin_torn_write(
        &mut self,
        cols: u16,
        rows: u16,
        payload: &[u8],
        written: usize,
    ) -> Result<(), ShmMapError> {
        if payload.len() > self.payload_capacity() || written > payload.len() {
            return Err(ShmMapError::SizeMismatch);
        }
        let header = Self::frame_header(cols, rows, payload);
        let _ = self.begin()?;
        self.store_frame(&header, &payload[..written]);
        Ok(())
    }

    /// Stores a raw header verbatim and publishes `header.generation` with `Release` ordering.
    ///
    /// Contract tests use this hook to forge hostile headers.
    pub fn publish_raw_header(&mut self, header: SrxPackedViewportHeaderPod) {
        let words = join_words(&header);
        for (i, word) in words.iter().enumerate() {
            if i != GENERATION_WORD {
                self.map.header_word(i).store(*word, Ordering::Relaxed);
            }
        }
        self.map
            .header_word(GENERATION_WORD)
            .store(header.generation, Ordering::Release);
        self.seq = header.generation;
    }
}

impl Drop for ShmViewportWriter {
    fn drop(&mut self) {
        unlink(&self.name);
    }
}

/// Created segment that unlinks its name on drop.
pub struct SegmentHandle {
    map: Option<Mapping>,
    name: CString,
}

impl fmt::Debug for SegmentHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SegmentHandle")
            .field("name", &self.name)
            .finish()
    }
}

impl Drop for SegmentHandle {
    fn drop(&mut self) {
        unlink(&self.name);
    }
}

fn unlink(name: &CString) {
    if name.as_bytes().is_empty() {
        return;
    }
    // SAFETY: `name` is a valid NUL-terminated C string for the duration of the call.
    let _ = unsafe { sys::shm_unlink(name.as_ptr()) };
}
