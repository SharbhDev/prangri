//! Six-surface taint provenance assurance banners (`PN-ASSURE-02`, `EXT_TAG_ASSURANCE_CARD`).

use core::fmt;

use pn_core::{WidgetId, apca_lc_abs_q16, scrub_k_inv_12, strip_unsafe_ui_chars};
use pn_sbc::{SbcThemeId, component_tokens, theme_swatches};

use crate::composites::{AlertBanner, DialogSheet, MAX_ALERT_TEXT_BYTES, ToastSeverity};
use crate::controls::ActionItem;

/// Extension TLV tag allocated for Sharbh `AssuranceCardExtV1` provenance payloads.
pub const EXT_TAG_ASSURANCE_CARD: u16 = 0x0008;

/// Capability flag bit allocated for `CapFlags::ASSURANCE_V1`.
pub const ASSURANCE_V1_CAP_BIT: u64 = 1u64 << 34;

/// Schema version required for [`AssuranceCardExtV1`].
pub const ASSURANCE_CARD_SCHEMA_VER: u8 = 1;

/// Maximum encoded TLV byte size for [`AssuranceCardExtV1`].
pub const MAX_ASSURANCE_CARD_EXT_BYTES: usize = 256;

/// Maximum ASCII byte length permitted for `taint_origin_label`.
pub const MAX_TAINT_ORIGIN_LABEL_BYTES: usize = 128;

/// Minimum APCA-W3 `Lc` contrast floor (`Q16.16`) for assurance body text (`Target: >= 60 Lc`).
pub const MIN_ASSURANCE_BODY_APCA_LC_Q16: u32 = 60 << 16;

/// Minimum APCA-W3 `Lc` contrast floor (`Q16.16`) for safety banners (`Target: >= 75 Lc`).
pub const MIN_ASSURANCE_BANNER_APCA_LC_Q16: u32 = 75 << 16;

fn sanitize_assurance_detail(raw: &str) -> String {
    let scrubbed = scrub_k_inv_12(raw);
    let mut cleaned = strip_unsafe_ui_chars(&scrubbed);
    if cleaned.len() > MAX_ALERT_TEXT_BYTES {
        let mut end = MAX_ALERT_TEXT_BYTES;
        while !cleaned.is_char_boundary(end) {
            end -= 1;
        }
        cleaned.truncate(end);
    }
    cleaned
}

/// Input provenance trust rank matching Sharbh `AssuranceCardExtV1`.
#[repr(u8)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AssuranceTrustRank {
    #[default]
    Trusted = 0,
    Workspace = 1,
    External = 2,
    Untrusted = 3,
}

impl AssuranceTrustRank {
    /// Returns the non-color uppercase trust-rank label.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Trusted => "TRUSTED",
            Self::Workspace => "WORKSPACE",
            Self::External => "EXTERNAL",
            Self::Untrusted => "UNTRUSTED",
        }
    }
}

/// Validation and anti-strip errors for [`AssuranceCardExtV1`] payloads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssuranceCardError {
    /// Extension `schema_ver` does not equal [`ASSURANCE_CARD_SCHEMA_VER`].
    InvalidSchemaVersion(u8),
    /// Provenance `taint_origin_label` is empty or whitespace-only.
    EmptyLabel,
    /// Provenance `taint_origin_label` exceeds [`MAX_TAINT_ORIGIN_LABEL_BYTES`].
    LabelTooLong { len: usize, max: usize },
    /// Provenance `taint_origin_label` contains non-ASCII, control, or untrimmed bytes.
    UnsafeLabel,
    /// Received `0x0008` extension from a peer without `ASSURANCE_V1` capability.
    UnexpectedExtensionWithoutCap,
    /// Tainted card omitted required `0x0008` extension under active `ASSURANCE_V1`.
    MissingExtensionOnTaintedCard,
}

impl fmt::Display for AssuranceCardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSchemaVersion(v) => {
                write!(
                    f,
                    "invalid assurance schema version {v} (expected {ASSURANCE_CARD_SCHEMA_VER})"
                )
            }
            Self::EmptyLabel => f.write_str("taint origin label is empty"),
            Self::LabelTooLong { len, max } => {
                write!(f, "taint origin label length {len} exceeds {max} bytes")
            }
            Self::UnsafeLabel => {
                f.write_str("taint origin label must be trimmed printable ASCII 0x20..=0x7E")
            }
            Self::UnexpectedExtensionWithoutCap => {
                f.write_str("unexpected 0x0008 extension without ASSURANCE_V1 capability")
            }
            Self::MissingExtensionOnTaintedCard => {
                f.write_str("missing 0x0008 extension on tainted approval card")
            }
        }
    }
}

impl core::error::Error for AssuranceCardError {}

/// Validated `EXT_TAG_ASSURANCE_CARD` (`0x0008`) provenance metadata.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssuranceCardExtV1 {
    pub schema_ver: u8,
    pub source_trust_rank: AssuranceTrustRank,
    pub taint_origin_label: String,
}

impl AssuranceCardExtV1 {
    /// Constructs and validates a v1 provenance extension payload.
    pub fn new(
        source_trust_rank: AssuranceTrustRank,
        taint_origin_label: impl Into<String>,
    ) -> Result<Self, AssuranceCardError> {
        let card = Self {
            schema_ver: ASSURANCE_CARD_SCHEMA_VER,
            source_trust_rank,
            taint_origin_label: taint_origin_label.into(),
        };
        card.validate()?;
        Ok(card)
    }

    /// Validates schema version, byte cap, and strict trimmed printable ASCII (`0x20..=0x7E`).
    pub fn validate(&self) -> Result<(), AssuranceCardError> {
        if self.schema_ver != ASSURANCE_CARD_SCHEMA_VER {
            return Err(AssuranceCardError::InvalidSchemaVersion(self.schema_ver));
        }
        if self.taint_origin_label.trim().is_empty() {
            return Err(AssuranceCardError::EmptyLabel);
        }
        if self.taint_origin_label.len() > MAX_TAINT_ORIGIN_LABEL_BYTES {
            return Err(AssuranceCardError::LabelTooLong {
                len: self.taint_origin_label.len(),
                max: MAX_TAINT_ORIGIN_LABEL_BYTES,
            });
        }
        if self.taint_origin_label.trim() != self.taint_origin_label
            || !self
                .taint_origin_label
                .bytes()
                .all(|b| (0x20..=0x7E).contains(&b))
        {
            return Err(AssuranceCardError::UnsafeLabel);
        }
        Ok(())
    }
}

/// Visual tone for six-surface assurance banners (`PN-ASSURE-02`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AssuranceBannerTone {
    Passed,
    ReviewNeeded,
    Blocked,
}

impl AssuranceBannerTone {
    /// Returns the non-color ASCII severity tag.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::Passed => "[PASS]",
            Self::ReviewNeeded => "[REVIEW]",
            Self::Blocked => "[BLOCKED]",
        }
    }

    /// Returns the human-readable status headline.
    #[must_use]
    pub const fn headline(self) -> &'static str {
        match self {
            Self::Passed => "Assurance Passed",
            Self::ReviewNeeded => "Assurance Review Needed",
            Self::Blocked => "Assurance Blocked",
        }
    }

    /// Maps this tone to its corresponding [`ToastSeverity`].
    #[must_use]
    pub const fn to_toast_severity(self) -> ToastSeverity {
        match self {
            Self::Passed => ToastSeverity::Pass,
            Self::ReviewNeeded => ToastSeverity::Warn,
            Self::Blocked => ToastSeverity::Fail,
        }
    }
}

/// Contrast-verified ARGB palette resolved for one assurance banner state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AssuranceBannerColors {
    pub bg_argb: u32,
    pub stripe_argb: u32,
    pub text_argb: u32,
    pub apca_lc_q16: u32,
}

/// Six-surface assurance banner view model aligned with Sharbh `srx-kit`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssuranceBannerViewModel {
    pub tone: AssuranceBannerTone,
    pub headline: String,
    pub detail: String,
    pub taint_label: Option<String>,
}

impl AssuranceBannerViewModel {
    /// Resolves tone stripe and text colors that meet [`MIN_ASSURANCE_BANNER_APCA_LC_Q16`].
    #[must_use]
    pub fn resolve_colors(&self, theme: SbcThemeId, cvd_safe: bool) -> AssuranceBannerColors {
        let swatches = theme_swatches(theme);
        let tokens = component_tokens(theme, cvd_safe);
        let bg = swatches.bg_canvas;
        let stripe = match self.tone {
            AssuranceBannerTone::Passed => tokens.status_pass,
            AssuranceBannerTone::ReviewNeeded => tokens.status_warn,
            AssuranceBannerTone::Blocked => tokens.status_fail,
        };
        let stripe_lc = apca_lc_abs_q16(stripe, bg);
        if stripe_lc >= MIN_ASSURANCE_BANNER_APCA_LC_Q16 {
            return AssuranceBannerColors {
                bg_argb: bg,
                stripe_argb: stripe,
                text_argb: stripe,
                apca_lc_q16: stripe_lc,
            };
        }
        let fg_lc = apca_lc_abs_q16(swatches.fg_primary, bg);
        if fg_lc >= MIN_ASSURANCE_BANNER_APCA_LC_Q16 {
            return AssuranceBannerColors {
                bg_argb: bg,
                stripe_argb: stripe,
                text_argb: swatches.fg_primary,
                apca_lc_q16: fg_lc,
            };
        }
        let white_lc = apca_lc_abs_q16(0xFFFF_FFFF, bg);
        let black_lc = apca_lc_abs_q16(0xFF00_0000, bg);
        let (text_argb, apca_lc_q16) = if white_lc >= black_lc {
            (0xFFFF_FFFF, white_lc)
        } else {
            (0xFF00_0000, black_lc)
        };
        AssuranceBannerColors {
            bg_argb: bg,
            stripe_argb: stripe,
            text_argb,
            apca_lc_q16,
        }
    }

    /// Formats sanitized detail text combined with optional provenance source label.
    #[must_use]
    pub fn formatted_body(&self) -> String {
        match (self.detail.is_empty(), self.taint_label.as_deref()) {
            (false, Some(label)) => format!("{} | Source: {label}", self.detail),
            (true, Some(label)) => format!("Source: {label}"),
            (_, None) => self.detail.clone(),
        }
    }

    /// Projects this banner into an [`AlertBanner`] widget (`Blocked` cannot be dismissed).
    #[must_use]
    pub fn to_alert_banner(&self, widget_id: WidgetId, action_label: Option<&str>) -> AlertBanner {
        let banner = AlertBanner::new(
            widget_id,
            self.tone.to_toast_severity(),
            &self.headline,
            self.formatted_body(),
        )
        .with_dismissible(!matches!(self.tone, AssuranceBannerTone::Blocked));
        match action_label {
            Some(label) => banner.with_action_label(label),
            None => banner,
        }
    }

    /// Projects this banner into a [`DialogSheet`] widget across desktop and mobile surfaces.
    #[must_use]
    pub fn to_dialog_sheet(
        &self,
        widget_id: WidgetId,
        actions: Vec<ActionItem>,
        open: bool,
    ) -> DialogSheet {
        DialogSheet::new(
            widget_id,
            &self.headline,
            self.formatted_body(),
            actions,
            open,
        )
    }
}

/// Formats an [`AssuranceBannerViewModel`] with capability negotiation and anti-strip checks.
///
/// Returns `Ok(None)` when `negotiated_assurance_v1` is `false` and `ext` is `None`.
pub fn format_assurance_banner(
    tone: AssuranceBannerTone,
    detail: &str,
    negotiated_assurance_v1: bool,
    tainted: bool,
    ext: Option<&AssuranceCardExtV1>,
) -> Result<Option<AssuranceBannerViewModel>, AssuranceCardError> {
    if !negotiated_assurance_v1 {
        if ext.is_some() {
            return Err(AssuranceCardError::UnexpectedExtensionWithoutCap);
        }
        return Ok(None);
    }
    if tainted && ext.is_none() {
        return Err(AssuranceCardError::MissingExtensionOnTaintedCard);
    }
    let taint_label = match ext {
        Some(card) => {
            card.validate()?;
            Some(format!(
                "[{}] {}",
                card.source_trust_rank.tag(),
                card.taint_origin_label
            ))
        }
        None => None,
    };
    Ok(Some(AssuranceBannerViewModel {
        tone,
        headline: format!("{} {}", tone.tag(), tone.headline()),
        detail: sanitize_assurance_detail(detail),
        taint_label,
    }))
}
