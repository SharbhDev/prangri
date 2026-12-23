//! Zero-dependency TV `72 h` soak and `W1`-`W5` graduation benchmark harness.

#![forbid(unsafe_code)]

pub mod tv_soak;
pub mod w1_w5;

/// Computes the nearest-rank percentile in microseconds over a sorted slice.
#[must_use]
pub fn percentile_us(sorted: &[u64], pct: usize) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let idx = (sorted.len().saturating_mul(pct.min(100))) / 100;
    let clamped = idx.min(sorted.len().saturating_sub(1));
    sorted.get(clamped).copied().unwrap_or(0)
}

/// Reads current process `VmRSS` in bytes from `/proc/self/status` when available.
#[must_use]
pub fn read_proc_vm_rss_bytes() -> Option<u64> {
    let raw = std::fs::read_to_string("/proc/self/status").ok()?;
    for line in raw.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            let kb_str = rest.split_whitespace().next()?;
            let kb = kb_str.parse::<u64>().ok()?;
            return Some(kb.saturating_mul(1024));
        }
    }
    None
}
