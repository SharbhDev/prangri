//! Read-only `PackedViewportFrameV1` SHM seqlock reader (`MAX_SEQLOCK_RETRIES = 4`).

use core::fmt;

/// Magic header identifying a `PackedViewportFrameV1` snapshot (`"SRXV"`).
pub const PACKED_VIEWPORT_MAGIC: u32 = 0x5352_5856;

/// Supported `PackedViewportFrameV1` schema version.
pub const PACKED_VIEWPORT_VERSION: u16 = 1;

/// Maximum consecutive torn-read retries before keeping the prior frame.
pub const MAX_SEQLOCK_RETRIES: u32 = 4;

/// Maximum viewport payload size accepted from shared memory (`4 MiB`).
pub const MAX_VIEWPORT_PAYLOAD_BYTES: usize = 4 * 1024 * 1024;

const FNV1A_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV1A_PRIME: u64 = 0x0000_0100_0000_01b3;

/// Immutable viewport snapshot published across the SHM boundary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackedViewportFrameV1 {
    pub magic: u32,
    pub version: u16,
    pub generation: u64,
    pub cols: u16,
    pub rows: u16,
    pub payload: Vec<u8>,
    pub fnv1a64: u64,
}

/// Fail-closed validation errors returned by [`PackedViewportReader::read_consistent`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShmError {
    /// Snapshot magic header does not match [`PACKED_VIEWPORT_MAGIC`].
    InvalidMagic,
    /// Snapshot version does not match [`PACKED_VIEWPORT_VERSION`].
    UnsupportedVersion,
    /// Payload size exceeds the mapping size or [`MAX_VIEWPORT_PAYLOAD_BYTES`].
    SizeMismatch,
    /// Seqlock failed to stabilize within [`MAX_SEQLOCK_RETRIES`] attempts.
    SeqlockExhausted { retries: u32 },
    /// Payload FNV-1a checksum does not match `frame.fnv1a64`.
    ChecksumMismatch,
    /// Viewport dimensions (`cols` or `rows`) are zero.
    InvalidDimensions,
}

impl fmt::Display for ShmError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidMagic => f.write_str("invalid PackedViewportFrameV1 magic"),
            Self::UnsupportedVersion => f.write_str("unsupported PackedViewportFrameV1 version"),
            Self::SizeMismatch => f.write_str("PackedViewportFrameV1 payload size mismatch"),
            Self::SeqlockExhausted { retries } => {
                write!(f, "seqlock exhausted after {retries} torn-read retries")
            }
            Self::ChecksumMismatch => f.write_str("PackedViewportFrameV1 checksum mismatch"),
            Self::InvalidDimensions => {
                f.write_str("PackedViewportFrameV1 dimensions must be non-zero")
            }
        }
    }
}

impl core::error::Error for ShmError {}

/// Computes the deterministic 64-bit FNV-1a checksum over viewport dimensions and payload.
#[must_use]
pub fn viewport_fnv1a64(cols: u16, rows: u16, payload: &[u8]) -> u64 {
    let mut hash = FNV1A_OFFSET_BASIS;
    for byte in cols.to_le_bytes().into_iter().chain(rows.to_le_bytes()) {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(FNV1A_PRIME);
    }
    for &byte in payload {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(FNV1A_PRIME);
    }
    hash
}

/// Seqlock-protected viewport reader that preserves the last consistent frame on contention.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PackedViewportReader {
    last_good: Option<PackedViewportFrameV1>,
    dropped_stale_frames: u64,
}

impl PackedViewportReader {
    /// Creates an empty reader with no prior consistent frame.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            last_good: None,
            dropped_stale_frames: 0,
        }
    }

    /// Borrows the most recent verified snapshot, if one was read.
    #[must_use]
    pub const fn last_good(&self) -> Option<&PackedViewportFrameV1> {
        self.last_good.as_ref()
    }

    /// Returns cumulative count of snapshots dropped after retry exhaustion.
    #[must_use]
    pub const fn dropped_stale_frames(&self) -> u64 {
        self.dropped_stale_frames
    }

    /// Samples up to [`MAX_SEQLOCK_RETRIES`] times until a consistent, checksum-verified frame is read.
    pub fn read_consistent<F>(
        &mut self,
        expected_mapping_bytes: usize,
        mut sample_fn: F,
    ) -> Result<&PackedViewportFrameV1, ShmError>
    where
        F: FnMut(u32) -> (u64, u64, PackedViewportFrameV1),
    {
        if expected_mapping_bytes == 0 || expected_mapping_bytes > MAX_VIEWPORT_PAYLOAD_BYTES {
            return Err(ShmError::SizeMismatch);
        }
        for attempt in 0..MAX_SEQLOCK_RETRIES {
            let (gen_before, gen_after, frame) = sample_fn(attempt);
            let is_stale_rollback = self
                .last_good
                .as_ref()
                .is_some_and(|prev| frame.generation < prev.generation);
            if gen_before == 0
                || !gen_before.is_multiple_of(2)
                || gen_before != gen_after
                || gen_after != frame.generation
                || is_stale_rollback
            {
                continue;
            }
            if frame.magic != PACKED_VIEWPORT_MAGIC {
                return Err(ShmError::InvalidMagic);
            }
            if frame.version != PACKED_VIEWPORT_VERSION {
                return Err(ShmError::UnsupportedVersion);
            }
            if frame.cols == 0 || frame.rows == 0 {
                return Err(ShmError::InvalidDimensions);
            }
            if frame.payload.len() > expected_mapping_bytes
                || frame.payload.len() > MAX_VIEWPORT_PAYLOAD_BYTES
            {
                return Err(ShmError::SizeMismatch);
            }
            let expected_hash = viewport_fnv1a64(frame.cols, frame.rows, &frame.payload);
            if frame.fnv1a64 != expected_hash {
                return Err(ShmError::ChecksumMismatch);
            }
            self.last_good = Some(frame);
            if let Some(ref good) = self.last_good {
                return Ok(good);
            }
        }

        self.dropped_stale_frames = self.dropped_stale_frames.saturating_add(1);
        Err(ShmError::SeqlockExhausted {
            retries: MAX_SEQLOCK_RETRIES,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_frame(cols: u16, rows: u16, generation: u64) -> PackedViewportFrameV1 {
        let payload = b"ok".to_vec();
        let fnv1a64 = viewport_fnv1a64(cols, rows, &payload);
        PackedViewportFrameV1 {
            magic: PACKED_VIEWPORT_MAGIC,
            version: PACKED_VIEWPORT_VERSION,
            generation,
            cols,
            rows,
            payload,
            fnv1a64,
        }
    }

    #[test]
    fn rejects_zero_or_oversized_mapping_zero_dims_and_uninitialized_generation() {
        let mut reader = PackedViewportReader::new();
        let valid = sample_frame(80, 24, 2);

        assert_eq!(
            reader.read_consistent(0, |_| (2, 2, valid.clone())),
            Err(ShmError::SizeMismatch)
        );
        assert_eq!(
            reader.read_consistent(MAX_VIEWPORT_PAYLOAD_BYTES + 1, |_| (2, 2, valid.clone())),
            Err(ShmError::SizeMismatch)
        );

        let zero_cols = sample_frame(0, 24, 2);
        assert_eq!(
            reader.read_consistent(64, |_| (2, 2, zero_cols.clone())),
            Err(ShmError::InvalidDimensions)
        );

        let zero_rows = sample_frame(80, 0, 2);
        assert_eq!(
            reader.read_consistent(64, |_| (2, 2, zero_rows.clone())),
            Err(ShmError::InvalidDimensions)
        );

        let uninit = sample_frame(80, 24, 0);
        assert_eq!(
            reader.read_consistent(64, |_| (0, 0, uninit.clone())),
            Err(ShmError::SeqlockExhausted {
                retries: MAX_SEQLOCK_RETRIES,
            })
        );
        assert_eq!(reader.dropped_stale_frames(), 1);
    }

    #[test]
    fn rejects_stale_generation_rollback_while_allowing_equal_or_newer_generations() {
        let mut reader = PackedViewportReader::new();
        let gen6 = sample_frame(80, 24, 6);
        assert_eq!(
            reader.read_consistent(64, |_| (6, 6, gen6.clone())),
            Ok(&gen6)
        );

        let stale = sample_frame(80, 24, 4);
        assert_eq!(
            reader.read_consistent(64, |_| (4, 4, stale.clone())),
            Err(ShmError::SeqlockExhausted {
                retries: MAX_SEQLOCK_RETRIES,
            })
        );
        assert_eq!(reader.dropped_stale_frames(), 1);
        assert_eq!(reader.last_good().map(|f| f.generation), Some(6));

        // Equal generation re-read still succeeds when no newer frame was published.
        assert_eq!(
            reader.read_consistent(64, |_| (6, 6, gen6.clone())),
            Ok(&gen6)
        );

        // Transient stale read followed by a fresh generation recovers cleanly.
        let gen8 = sample_frame(80, 24, 8);
        assert_eq!(
            reader.read_consistent(64, |attempt| {
                if attempt == 0 {
                    (4, 4, stale.clone())
                } else {
                    (8, 8, gen8.clone())
                }
            }),
            Ok(&gen8)
        );
        assert_eq!(reader.last_good().map(|f| f.generation), Some(8));
    }

    #[test]
    fn retries_past_torn_frames_with_corrupt_header_fields() {
        let mut reader = PackedViewportReader::new();
        let torn = PackedViewportFrameV1 {
            magic: 0,
            version: 99,
            generation: 3,
            cols: 0,
            rows: 0,
            payload: vec![0u8; 128],
            fnv1a64: 0,
        };
        let good = sample_frame(80, 24, 4);

        let res = reader.read_consistent(64, |attempt| match attempt {
            0 => (3, 3, torn.clone()),
            1 => (2, 4, torn.clone()),
            2 => (4, 4, torn.clone()),
            _ => (4, 4, good.clone()),
        });
        assert_eq!(res, Ok(&good));
        assert_eq!(reader.dropped_stale_frames(), 0);
    }
}
