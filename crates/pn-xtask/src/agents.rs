//! Thin delegator forwarding `agents render|check` to canonical `srx-flow`.

use std::path::Path;

pub fn render(repo_root: &Path) -> Result<(), String> {
    crate::flow::run(repo_root, &["agents".to_owned(), "render".to_owned()])
}

pub fn check(repo_root: &Path) -> Result<(), String> {
    crate::flow::run(repo_root, &["agents".to_owned(), "check".to_owned()])
}
