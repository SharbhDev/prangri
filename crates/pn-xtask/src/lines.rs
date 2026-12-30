//! Warns about hand-written source files over the line limit (issue `#324`).

use std::fs::{self, File};
use std::io::Read;
use std::path::Path;
use std::process::Command;

/// Maximum line count of a hand-written source file.
pub const MAX_HAND_WRITTEN_LINES: usize = 800;

/// File extensions that count as source files.
const SOURCE_EXTENSIONS: &[&str] = &["c", "cpp", "css", "h", "rs", "sn", "yml"];

/// Marker for a generated file. It must be in the first [`MARKER_LINES`] lines.
const GENERATED_MARKER: &str = "@generated";
const MARKER_LINES: usize = 5;

const MAX_SOURCE_BYTES: u64 = 8 * 1024 * 1024;

/// Files that are over the limit and must stay whole for now.
///
/// Do not add a new file here to silence a warning. Split the file.
/// Only a mirrored, parity-gated, or checksum-locked file can join this list without a split.
/// `scripts/README.md` states this policy.
pub const KNOWN_LARGE_FILES: &[&str] = &[
    // Engine core that the `sharbh` parity gate requires to match across repositories
    // (`cargo xtask flagship sync`). Split it in all copies at the same time.
    "crates/pn-flagship/src/core/blitz.rs",
    "crates/pn-flagship/src/core/bomber.rs",
    "crates/pn-flagship/src/core/breaker.rs",
    "crates/pn-flagship/src/core/burst.rs",
    "crates/pn-flagship/src/core/climb.rs",
    "crates/pn-flagship/src/core/defend.rs",
    "crates/pn-flagship/src/core/drift.rs",
    "crates/pn-flagship/src/core/golf.rs",
    "crates/pn-flagship/src/core/invade.rs",
    "crates/pn-flagship/src/core/match3.rs",
    "crates/pn-flagship/src/core/maze.rs",
    "crates/pn-flagship/src/core/pinball.rs",
    "crates/pn-flagship/src/core/pool.rs",
    "crates/pn-flagship/src/core/runner.rs",
    "crates/pn-flagship/src/core/star.rs",
    "crates/pn-flagship/src/core/tank.rs",
    "crates/pn-flagship/src/core/tower.rs",
    "crates/pn-flagship/src/core/viper.rs",
    "crates/pn-flagship/src/core/webgl2/encoder.rs",
    // Mirrored files and data tables shared with sibling sites.
    "crates/pn-site/src/core/http.rs",
    "crates/pn-site/src/icons/file_icons.rs",
    "crates/pn-site/src/icons/ir.rs",
    "crates/pn-site/src/icons/trinity_vectors.rs",
    "crates/pn-site/src/icons/ui_icons.rs",
    "crates/pn-web/src/components.css",
    // SHA-256 locked cores shared with sibling `xtask` crates.
    "crates/pn-xtask/src/agents_core.rs",
    "crates/pn-xtask/src/learn_core.rs",
    "crates/pn-xtask/src/refcheck_core.rs",
    // Not split yet: a split changes CI jobs or generated C11.
    ".github/workflows/ci.yml",
    "wave3/pn_core/src/fidelity.sn",
];

/// Returns each path in `paths` that is over the limit and needs a warning.
///
/// Skips non-source, generated, known, missing, and symlink paths.
pub fn large_files(repo_root: &Path, paths: &[String]) -> Vec<(String, usize)> {
    paths
        .iter()
        .filter(|rel| !KNOWN_LARGE_FILES.contains(&rel.as_str()))
        .filter(|rel| {
            Path::new(rel)
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| SOURCE_EXTENSIONS.contains(&e))
        })
        .filter_map(|rel| {
            let text = read_source(&repo_root.join(rel))?;
            let generated = text
                .lines()
                .take(MARKER_LINES)
                .any(|line| line.contains(GENERATED_MARKER));
            let count = text.lines().count();
            (!generated && count > MAX_HAND_WRITTEN_LINES).then(|| (rel.clone(), count))
        })
        .collect()
}

fn read_source(path: &Path) -> Option<String> {
    if !fs::symlink_metadata(path).ok()?.file_type().is_file() {
        return None;
    }
    let mut bytes = Vec::new();
    File::open(path)
        .ok()?
        .take(MAX_SOURCE_BYTES)
        .read_to_end(&mut bytes)
        .ok()?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

/// Prints one warning for each new large file. Large files do not fail the check.
pub fn check(repo_root: &Path) -> Result<(), String> {
    let output = Command::new("git")
        .current_dir(repo_root)
        .args([
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ])
        .output()
        .map_err(|e| format!("Failed running git ls-files: {e}"))?;
    if !output.status.success() {
        return Err(format!("git ls-files exited with {}.", output.status));
    }
    let paths: Vec<String> = String::from_utf8_lossy(&output.stdout)
        .split('\0')
        .filter(|p| !p.is_empty())
        .map(str::to_owned)
        .collect();
    let large = large_files(repo_root, &paths);
    for (path, count) in &large {
        println!(
            "WARNING: {path} has {count} lines (limit {MAX_HAND_WRITTEN_LINES}). \
             Split it, or add {GENERATED_MARKER} if a tool writes it."
        );
    }
    println!(
        "OK: lines check finished ({} new large files).",
        large.len()
    );
    Ok(())
}

#[cfg(test)]
mod tests;
