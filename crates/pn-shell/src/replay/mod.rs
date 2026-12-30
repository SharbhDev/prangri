//! Deterministic offline JSON replay runner (`ADR-0008`, `PN-F-033`).
//!
//! Reuses `pn_platform::JsonParser` so runtime renderer crates stay parser-free.

mod event;
mod fixture;
mod run;
mod sanitize;
mod types;

pub use fixture::parse_replay_fixture;
pub use run::run_replay_json;
pub use types::{ReplayError, ReplayEvent, ReplayFixture, ReplayOutput};

/// Canonical schema version accepted by [`run_replay_json`].
pub const REPLAY_SCHEMA_VERSION: u32 = 1;

/// Default maximum number of events accepted in one replay fixture (`ADR-0008`: `1_024`).
pub const DEFAULT_MAX_REPLAY_EVENTS: usize = 1_024;

/// Default maximum replay fixture file bytes (`ADR-0008`: `262_144`).
pub const DEFAULT_MAX_REPLAY_FILE_BYTES: usize = 262_144;

#[cfg(test)]
mod tests;
