//! Per-title copy for the flagship game pages.

mod early;
mod recent;

/// Title, lead, genre, start label, controls, two meter labels, and alternate titles.
pub(super) type FlagshipCopy = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    [(&'static str, &'static str); 12],
);

pub(super) fn flagship_copy(slug: &str) -> FlagshipCopy {
    if let Some(copy) = early::flagship_copy_early(slug) {
        return copy;
    }
    recent::flagship_copy_recent(slug)
}
