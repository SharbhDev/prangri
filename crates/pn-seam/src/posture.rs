//! Zero-BLE air-gap and proximity posture view models (`Prangri ADR-0007`).

/// Semantic badge label displayed while `AirgapLocal` egress posture is active.
pub const AIRGAP_BADGE_LOCAL: &str = "AIRGAP:LOCAL";

/// Maximum allowed proximity session TTL (`24 h`, matching `srx-collab`, `srx-kit`, and `srx`).
pub const PROXIMITY_MAX_TTL_SECS: u64 = 86_400;

/// Semantic badge label displayed while the out-of-process proximity worker is active.
pub const PROXIMITY_BADGE_ACTIVE: &str = "BLE:ACTIVE";

/// User disclosure warning about BLE Generic Access Device Name (`0x2A00`) exposure.
pub const PROXIMITY_HOSTNAME_EXPOSURE_WARNING: &str =
    "BLE GATT 0x2A00 may expose the OS device hostname to nearby scanners.";

/// User disclosure explaining Bluetooth controller power state after worker shutdown.
pub const PROXIMITY_CONTROLLER_POWER_DISCLOSURE: &str = "Stopping srx-proximity leaves the OS Bluetooth controller powered on; disable Bluetooth in OS settings if required.";

/// Fallback CLI hint displayed for payloads exceeding the proximity transfer limit.
pub const PROXIMITY_OVERSIZE_FALLBACK_HINT: &str = "srx bundle export --change <id>";

/// Host egress posture reflected in air-gap UI views.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AirgapBadgeState {
    #[default]
    AirgapLocal,
    LanVpnMesh,
    InternetRelay,
}

/// Host radio advisory reported by the Sharbh host daemon.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RadioAdvisory {
    Clear,
    Active,
    #[default]
    Partial,
}

/// Pending offline export receipt confirmation displayed across `StranglerSeam`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AirgapReceiptPrompt {
    pub receipt_id: String,
    pub issuer_key_id: String,
    pub org_mdm_authorized: bool,
    pub expires_in_secs: u64,
}

fn is_windows_reserved_stem(id: &str) -> bool {
    let stem = id.split('.').next().unwrap_or(id).to_ascii_uppercase();
    matches!(
        stem.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

impl AirgapReceiptPrompt {
    /// Maximum allowed receipt TTL (`7 days`).
    pub const MAX_EXPIRES_IN_SECS: u64 = 7 * 86_400;

    fn is_safe_id_byte(b: u8) -> bool {
        b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b':')
    }

    /// Validates fail-closed receipt fields before presenting a `SafetyModal`.
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.receipt_id.is_empty()
            || self.receipt_id.len() > 64
            || self.receipt_id == "."
            || self.receipt_id == ".."
            || self.receipt_id.starts_with('-')
            || self.receipt_id.starts_with('.')
            || self.receipt_id.ends_with('.')
            || self.receipt_id.contains("..")
            || is_windows_reserved_stem(&self.receipt_id)
        {
            return Err("receipt_id must be 1..=64 safe ASCII bytes");
        }
        if !self.receipt_id.bytes().all(Self::is_safe_id_byte) {
            return Err("receipt_id contains invalid characters");
        }
        if self.issuer_key_id.is_empty()
            || self.issuer_key_id.len() > 128
            || self.issuer_key_id == "."
            || self.issuer_key_id == ".."
            || self.issuer_key_id.starts_with('-')
            || self.issuer_key_id.starts_with('.')
            || self.issuer_key_id.ends_with('.')
            || self.issuer_key_id.contains("..")
            || is_windows_reserved_stem(&self.issuer_key_id)
        {
            return Err("issuer_key_id must be 1..=128 safe ASCII bytes");
        }
        if !self.issuer_key_id.bytes().all(Self::is_safe_id_byte) {
            return Err("issuer_key_id contains invalid characters");
        }
        if self.expires_in_secs == 0 || self.expires_in_secs > Self::MAX_EXPIRES_IN_SECS {
            return Err("expires_in_secs must be within 1..=604800");
        }
        Ok(())
    }
}

/// Semantic air-gap status payload rendered by `gpui` and `srx-sbc` hosts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AirgapViewModel {
    pub egress_state: AirgapBadgeState,
    pub radio_advisory: RadioAdvisory,
    pub badge_label: String,
    pub lane_b_diff_sanitized: bool,
    pub pending_receipt: Option<AirgapReceiptPrompt>,
}

impl AirgapViewModel {
    /// Builds a view model from host egress and radio advisory posture.
    pub fn from_posture(egress_state: AirgapBadgeState, radio_advisory: RadioAdvisory) -> Self {
        let badge_label = match egress_state {
            AirgapBadgeState::AirgapLocal => AIRGAP_BADGE_LOCAL.to_owned(),
            AirgapBadgeState::LanVpnMesh => "LAN:MESH".to_owned(),
            AirgapBadgeState::InternetRelay => "EGRESS:RELAY".to_owned(),
        };
        Self {
            egress_state,
            radio_advisory,
            badge_label,
            lane_b_diff_sanitized: true,
            pending_receipt: None,
        }
    }
}

/// Proximity posture mirrored from the Sharbh host daemon (`ADR-0018`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ProximityPostureView {
    #[default]
    Disabled,
    PairedTeamDtn,
    CarrierRelay,
}

/// Foreground manual pairing prompt shown only during explicit user pairing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProximityPairingSheet {
    pub peer_short_fingerprint: String,
    pub session_ttl_secs: u64,
    pub foreground_manual_only: bool,
}

impl ProximityPairingSheet {
    /// Maximum allowed foreground pairing session TTL (`24 h`).
    pub const MAX_TTL_SECS: u64 = 86_400;

    /// Validates fail-closed pairing sheet invariants before presenting a `SafetyModal`.
    pub fn validate(&self) -> Result<(), &'static str> {
        if !self.foreground_manual_only {
            return Err("proximity pairing requires foreground manual mode");
        }
        if self.session_ttl_secs == 0 || self.session_ttl_secs > Self::MAX_TTL_SECS {
            return Err("proximity pairing session_ttl_secs must be within 1..=86400");
        }
        if self
            .peer_short_fingerprint
            .chars()
            .any(|c| c.is_control() || is_bidi_or_invisible(c))
        {
            return Err("peer_short_fingerprint contains control or invisible characters");
        }
        if self.peer_short_fingerprint.is_empty()
            || self.peer_short_fingerprint.len() > 64
            || self.peer_short_fingerprint != self.peer_short_fingerprint.trim()
            || self.peer_short_fingerprint.starts_with('-')
        {
            return Err(
                "peer_short_fingerprint must be 1..=64 trimmed printable ASCII bytes without leading dash",
            );
        }
        if !self
            .peer_short_fingerprint
            .bytes()
            .all(|b| b.is_ascii_graphic() || b == b' ')
        {
            return Err("peer_short_fingerprint contains non-printable bytes");
        }
        Ok(())
    }
}

/// Semantic proximity status payload rendered by `gpui` and `srx-sbc` hosts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProximityViewModel {
    pub posture: ProximityPostureView,
    pub radio_active: bool,
    pub badge_label: String,
    pub ttl_remaining_secs: u64,
    pub hostname_exposure_warning: String,
    pub controller_power_disclosure: String,
    pub oversize_fallback_hint: String,
    pub pairing_sheet: Option<ProximityPairingSheet>,
}

impl ProximityViewModel {
    /// Returns the fail-closed disabled proximity view model.
    pub fn disabled() -> Self {
        Self {
            posture: ProximityPostureView::Disabled,
            radio_active: false,
            badge_label: String::new(),
            ttl_remaining_secs: 0,
            hostname_exposure_warning: PROXIMITY_HOSTNAME_EXPOSURE_WARNING.to_owned(),
            controller_power_disclosure: PROXIMITY_CONTROLLER_POWER_DISCLOSURE.to_owned(),
            oversize_fallback_hint: PROXIMITY_OVERSIZE_FALLBACK_HINT.to_owned(),
            pairing_sheet: None,
        }
    }

    /// Returns `true` when proximity radio is active with valid `PairedTeamDtn` posture and TTL.
    #[must_use]
    pub const fn is_active_valid(&self) -> bool {
        self.radio_active
            && matches!(self.posture, ProximityPostureView::PairedTeamDtn)
            && self.ttl_remaining_secs > 0
            && self.ttl_remaining_secs <= PROXIMITY_MAX_TTL_SECS
    }

    /// Validates proximity posture, TTL, and pairing sheet invariants fail-closed.
    pub fn validate(&self) -> Result<(), &'static str> {
        if !self.radio_active {
            if self.pairing_sheet.is_some() {
                return Err("inactive proximity view must not carry pairing sheet");
            }
            if self.posture != ProximityPostureView::Disabled {
                return Err("inactive proximity view must use Disabled posture");
            }
            if self.ttl_remaining_secs != 0 {
                return Err("inactive proximity view must have zero TTL");
            }
            if !self.badge_label.is_empty() {
                return Err("inactive proximity view must have empty badge_label");
            }
            return Ok(());
        }
        if !self.is_active_valid() {
            return Err("active proximity view requires PairedTeamDtn posture and non-zero TTL");
        }
        if self.badge_label.is_empty()
            || self
                .badge_label
                .chars()
                .any(|c| c.is_control() || is_bidi_or_invisible(c))
        {
            return Err("active proximity view requires clean non-empty badge_label");
        }
        for disclosure in [
            self.hostname_exposure_warning.as_str(),
            self.controller_power_disclosure.as_str(),
            self.oversize_fallback_hint.as_str(),
        ] {
            if disclosure.is_empty()
                || disclosure
                    .chars()
                    .any(|c| c.is_control() || is_bidi_or_invisible(c))
            {
                return Err("active proximity view requires clean non-empty disclosures");
            }
        }
        if let Some(ref sheet) = self.pairing_sheet {
            sheet.validate()?;
        }
        Ok(())
    }

    /// Returns an active `PairedTeamDtn` proximity view model with mandatory disclosures.
    ///
    /// Fails closed to [`Self::disabled`] when `ttl_remaining_secs == 0 || ttl_remaining_secs > PROXIMITY_MAX_TTL_SECS`.
    pub fn active(ttl_remaining_secs: u64, pairing_sheet: Option<ProximityPairingSheet>) -> Self {
        if ttl_remaining_secs == 0 || ttl_remaining_secs > PROXIMITY_MAX_TTL_SECS {
            return Self::disabled();
        }
        Self {
            posture: ProximityPostureView::PairedTeamDtn,
            radio_active: true,
            badge_label: PROXIMITY_BADGE_ACTIVE.to_owned(),
            ttl_remaining_secs,
            hostname_exposure_warning: PROXIMITY_HOSTNAME_EXPOSURE_WARNING.to_owned(),
            controller_power_disclosure: PROXIMITY_CONTROLLER_POWER_DISCLOSURE.to_owned(),
            oversize_fallback_hint: PROXIMITY_OVERSIZE_FALLBACK_HINT.to_owned(),
            pairing_sheet: pairing_sheet.filter(|s| s.validate().is_ok()),
        }
    }

    /// Returns the disabled view model enforced when `AirgapLocal` overrides proximity.
    pub fn for_airgap_override() -> Self {
        Self::disabled()
    }
}

const fn is_bidi_or_invisible(ch: char) -> bool {
    matches!(
        ch,
        '\u{00AD}'
            | '\u{034F}'
            | '\u{0600}'..='\u{0605}'
            | '\u{061C}'
            | '\u{06DD}'
            | '\u{070F}'
            | '\u{0890}'..='\u{0891}'
            | '\u{08E2}'
            | '\u{115F}'..='\u{1160}'
            | '\u{17B4}'..='\u{17B5}'
            | '\u{180B}'..='\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{3164}'
            | '\u{FE00}'..='\u{FE0F}'
            | '\u{FEFF}'
            | '\u{FFA0}'
            | '\u{FFF9}'..='\u{FFFB}'
            | '\u{1BCA0}'..='\u{1BCA3}'
            | '\u{1D173}'..='\u{1D17A}'
            | '\u{E0000}'..='\u{E007F}'
            | '\u{E0100}'..='\u{E01EF}'
    )
}

fn skip_csi_sequence(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) {
    while let Some(&c) = chars.peek() {
        if ('0'..='?').contains(&c) {
            let _ = chars.next();
        } else {
            break;
        }
    }
    while let Some(&c) = chars.peek() {
        if (' '..='/').contains(&c) {
            let _ = chars.next();
        } else {
            break;
        }
    }
    if let Some(&c) = chars.peek()
        && ('@'..='~').contains(&c)
    {
        let _ = chars.next();
    }
}

fn skip_st_sequence(chars: &mut std::iter::Peekable<std::str::Chars<'_>>, allow_bel: bool) {
    while let Some(c) = chars.next() {
        if (allow_bel && c == '\x07') || c == '\u{009C}' {
            break;
        }
        if c == '\x1b' && chars.peek().copied() == Some('\\') {
            let _ = chars.next();
            break;
        }
    }
}

/// Strips 7-bit/8-bit ANSI CSI/OSC/DCS/SOS/PM/APC escapes, C0/C1 control chars (except `\n` and `\t`), and BiDi/invisible chars.
pub fn sanitize_lane_b_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            match chars.peek().copied() {
                Some('[') => {
                    let _ = chars.next();
                    skip_csi_sequence(&mut chars);
                }
                Some(']') => {
                    let _ = chars.next();
                    skip_st_sequence(&mut chars, true);
                }
                Some('P' | 'X' | '^' | '_') => {
                    let _ = chars.next();
                    skip_st_sequence(&mut chars, false);
                }
                Some('(' | ')' | '*' | '+' | '#' | '%') => {
                    let _ = chars.next();
                    if let Some(&c) = chars.peek()
                        && ('0'..='~').contains(&c)
                    {
                        let _ = chars.next();
                    }
                }
                _ => {}
            }
            continue;
        }
        if ch == '\u{009B}' {
            skip_csi_sequence(&mut chars);
            continue;
        }
        if ch == '\u{009D}' {
            skip_st_sequence(&mut chars, true);
            continue;
        }
        if matches!(ch, '\u{0090}' | '\u{0098}' | '\u{009E}' | '\u{009F}') {
            skip_st_sequence(&mut chars, false);
            continue;
        }
        let code = ch as u32;
        if (code <= 0x1F && ch != '\n' && ch != '\t') || (0x7F..=0x9F).contains(&code) {
            continue;
        }
        if is_bidi_or_invisible(ch) {
            continue;
        }
        out.push(ch);
    }
    out
}

/// Active proximity transport mode surfaced in DTN spool HUD views.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DtnTransportMode {
    #[default]
    Disabled,
    Gatt,
    L2capCoc,
}

/// Fixed binary wire length for `SnDtnSpoolTelemetry` (`mode: u8` + four `u32` LE counters).
pub const DTN_TELEMETRY_WIRE_BYTES: usize = 1 + 4 * 4;

impl DtnTransportMode {
    /// Parses a wire transport string, returning `None` for disabled or unknown modes.
    #[must_use]
    pub fn from_wire(raw: &str) -> Option<Self> {
        match raw {
            "gatt" => Some(Self::Gatt),
            "l2cap_coc" => Some(Self::L2capCoc),
            _ => None,
        }
    }

    /// Parses a binary wire transport byte (`0`=Disabled, `1`=GATT, `2`=L2CAP CoC).
    #[must_use]
    pub const fn from_wire_byte(b: u8) -> Option<Self> {
        match b {
            0 => Some(Self::Disabled),
            1 => Some(Self::Gatt),
            2 => Some(Self::L2capCoc),
            _ => None,
        }
    }

    /// Encodes this transport mode into its canonical `shulni` wire byte.
    #[must_use]
    pub const fn to_wire_byte(self) -> u8 {
        match self {
            Self::Disabled => 0,
            Self::Gatt => 1,
            Self::L2capCoc => 2,
        }
    }

    /// Returns the short HUD badge label for an active transport mode.
    #[must_use]
    pub const fn badge_label(&self) -> Option<&'static str> {
        match self {
            Self::Disabled => None,
            Self::Gatt => Some("GATT"),
            Self::L2capCoc => Some("L2CAP"),
        }
    }
}

/// Read-only DTN carrier spool telemetry snapshot shared across Prangri shells.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DtnSpoolHudView {
    pub transport: DtnTransportMode,
    pub queued_bundles: u32,
    pub control_bundles: u32,
    pub bulk_bundles: u32,
    pub tombstones: u32,
}

impl DtnSpoolHudView {
    /// Returns a fail-closed zeroed HUD state with transport disabled.
    #[must_use]
    pub const fn disabled() -> Self {
        Self {
            transport: DtnTransportMode::Disabled,
            queued_bundles: 0,
            control_bundles: 0,
            bulk_bundles: 0,
            tombstones: 0,
        }
    }

    /// Parses wire telemetry, normalizing queue total and failing closed on invalid modes.
    #[must_use]
    pub fn from_wire(
        mode: Option<&str>,
        queued: u32,
        control: u32,
        bulk: u32,
        tombstones: u32,
    ) -> Self {
        let Some(transport) = mode.and_then(DtnTransportMode::from_wire) else {
            return Self::disabled();
        };
        let Some(min_q) = control.checked_add(bulk) else {
            return Self::disabled();
        };
        Self {
            transport,
            queued_bundles: queued.max(min_q),
            control_bundles: control,
            bulk_bundles: bulk,
            tombstones,
        }
    }

    /// Encodes this telemetry snapshot into the canonical 17-byte `shulni` binary wire format.
    pub fn to_binary_wire(&self) -> Result<[u8; DTN_TELEMETRY_WIRE_BYTES], &'static str> {
        if self.transport == DtnTransportMode::Disabled
            && (self.queued_bundles | self.control_bundles | self.bulk_bundles | self.tombstones)
                != 0
        {
            return Err("disabled DTN telemetry must have zero counters");
        }
        let sum = self
            .control_bundles
            .checked_add(self.bulk_bundles)
            .ok_or("DTN telemetry counter overflow")?;
        if self.queued_bundles < sum {
            return Err("queued_bundles must be >= control + bulk");
        }
        let mut out = [0u8; DTN_TELEMETRY_WIRE_BYTES];
        out[0] = self.transport.to_wire_byte();
        out[1..5].copy_from_slice(&self.queued_bundles.to_le_bytes());
        out[5..9].copy_from_slice(&self.control_bundles.to_le_bytes());
        out[9..13].copy_from_slice(&self.bulk_bundles.to_le_bytes());
        out[13..17].copy_from_slice(&self.tombstones.to_le_bytes());
        Ok(out)
    }

    /// Decodes a 17-byte `shulni` binary telemetry frame fail-closed.
    pub fn from_binary_wire(raw: &[u8]) -> Result<Self, &'static str> {
        if raw.len() != DTN_TELEMETRY_WIRE_BYTES {
            return Err("invalid DTN telemetry wire length");
        }
        let transport =
            DtnTransportMode::from_wire_byte(raw[0]).ok_or("unknown DTN transport wire byte")?;
        let queued_bundles = u32::from_le_bytes([raw[1], raw[2], raw[3], raw[4]]);
        let control_bundles = u32::from_le_bytes([raw[5], raw[6], raw[7], raw[8]]);
        let bulk_bundles = u32::from_le_bytes([raw[9], raw[10], raw[11], raw[12]]);
        let tombstones = u32::from_le_bytes([raw[13], raw[14], raw[15], raw[16]]);
        if transport == DtnTransportMode::Disabled
            && (queued_bundles | control_bundles | bulk_bundles | tombstones) != 0
        {
            return Err("disabled DTN telemetry must have zero counters");
        }
        let sum = control_bundles
            .checked_add(bulk_bundles)
            .ok_or("DTN telemetry counter overflow")?;
        if queued_bundles < sum {
            return Err("queued_bundles must be >= control + bulk");
        }
        Ok(Self {
            transport,
            queued_bundles,
            control_bundles,
            bulk_bundles,
            tombstones,
        })
    }

    /// Formats a compact DTN spool HUD badge when transport is active.
    #[must_use]
    pub fn summary_badge(&self) -> Option<String> {
        let label = self.transport.badge_label()?;
        let sum = self.control_bundles.checked_add(self.bulk_bundles)?;
        let effective_queued = self.queued_bundles.max(sum);
        Some(format!(
            "[BLE:{label}] q={effective_queued} ctrl={} bulk={} tomb={}",
            self.control_bundles, self.bulk_bundles, self.tombstones
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn airgap_view_model_matches_posture() {
        let local =
            AirgapViewModel::from_posture(AirgapBadgeState::AirgapLocal, RadioAdvisory::Clear);
        assert_eq!(local.badge_label, AIRGAP_BADGE_LOCAL);
        assert_eq!(local.egress_state, AirgapBadgeState::AirgapLocal);
        assert_eq!(local.radio_advisory, RadioAdvisory::Clear);
        assert!(local.lane_b_diff_sanitized);
        assert!(local.pending_receipt.is_none());

        let lan =
            AirgapViewModel::from_posture(AirgapBadgeState::LanVpnMesh, RadioAdvisory::Partial);
        assert_eq!(lan.badge_label, "LAN:MESH");
        let relay =
            AirgapViewModel::from_posture(AirgapBadgeState::InternetRelay, RadioAdvisory::Active);
        assert_eq!(relay.badge_label, "EGRESS:RELAY");
    }

    #[test]
    fn dtn_spool_hud_view_fails_closed_on_u32_counter_overflow() {
        assert_eq!(
            DtnSpoolHudView::from_wire(Some("gatt"), u32::MAX, u32::MAX, 1, 0),
            DtnSpoolHudView::disabled()
        );
        let overflow = DtnSpoolHudView {
            transport: DtnTransportMode::L2capCoc,
            queued_bundles: u32::MAX,
            control_bundles: u32::MAX,
            bulk_bundles: 1,
            tombstones: 0,
        };
        assert!(overflow.to_binary_wire().is_err());
        assert_eq!(overflow.summary_badge(), None);

        let mut raw = [0u8; DTN_TELEMETRY_WIRE_BYTES];
        raw[0] = 2;
        raw[1..5].copy_from_slice(&u32::MAX.to_le_bytes());
        raw[5..9].copy_from_slice(&u32::MAX.to_le_bytes());
        raw[9..13].copy_from_slice(&1u32.to_le_bytes());
        assert!(DtnSpoolHudView::from_binary_wire(&raw).is_err());
    }

    #[test]
    fn dtn_spool_hud_binary_wire_matches_shulni_and_fails_closed() {
        let disabled = DtnSpoolHudView::disabled();
        let dis_bytes = disabled
            .to_binary_wire()
            .unwrap_or_else(|e| panic!("encode disabled failed: {e}"));
        assert_eq!(dis_bytes, [0u8; DTN_TELEMETRY_WIRE_BYTES]);
        assert_eq!(DtnSpoolHudView::from_binary_wire(&dis_bytes), Ok(disabled));

        let l2cap = DtnSpoolHudView {
            transport: DtnTransportMode::L2capCoc,
            queued_bundles: 7,
            control_bundles: 2,
            bulk_bundles: 4,
            tombstones: 3,
        };
        let wire = l2cap
            .to_binary_wire()
            .unwrap_or_else(|e| panic!("encode l2cap failed: {e}"));
        assert_eq!(wire[0], 2);
        assert_eq!(wire[1..5], 7u32.to_le_bytes());
        assert_eq!(wire[5..9], 2u32.to_le_bytes());
        assert_eq!(wire[9..13], 4u32.to_le_bytes());
        assert_eq!(wire[13..17], 3u32.to_le_bytes());
        assert_eq!(DtnSpoolHudView::from_binary_wire(&wire), Ok(l2cap));

        let gatt = DtnSpoolHudView {
            transport: DtnTransportMode::Gatt,
            queued_bundles: 3,
            control_bundles: 1,
            bulk_bundles: 2,
            tombstones: 0,
        };
        let gatt_wire = gatt
            .to_binary_wire()
            .unwrap_or_else(|e| panic!("encode gatt failed: {e}"));
        assert_eq!(gatt_wire[0], 1);
        assert_eq!(DtnSpoolHudView::from_binary_wire(&gatt_wire), Ok(gatt));

        // Fail-closed checks: short, trailing, bad mode, disabled+nonzero, queued < ctrl+bulk.
        assert!(DtnSpoolHudView::from_binary_wire(&wire[..16]).is_err());
        let mut trailing = [0u8; DTN_TELEMETRY_WIRE_BYTES + 1];
        trailing[..DTN_TELEMETRY_WIRE_BYTES].copy_from_slice(&wire);
        assert!(DtnSpoolHudView::from_binary_wire(&trailing).is_err());
        let mut bad_mode = wire;
        bad_mode[0] = 9;
        assert!(DtnSpoolHudView::from_binary_wire(&bad_mode).is_err());
        let mut bad_disabled = [0u8; DTN_TELEMETRY_WIRE_BYTES];
        bad_disabled[1..5].copy_from_slice(&1u32.to_le_bytes());
        assert!(DtnSpoolHudView::from_binary_wire(&bad_disabled).is_err());
        let mut bad_queued = wire;
        bad_queued[1..5].copy_from_slice(&5u32.to_le_bytes());
        assert!(DtnSpoolHudView::from_binary_wire(&bad_queued).is_err());
    }

    #[test]
    fn proximity_view_model_active_and_airgap_override() {
        let sheet = ProximityPairingSheet {
            peer_short_fingerprint: "ab12cd34".to_owned(),
            session_ttl_secs: 14_400,
            foreground_manual_only: true,
        };
        let active = ProximityViewModel::active(3_600, Some(sheet.clone()));
        assert!(active.radio_active);
        assert_eq!(active.posture, ProximityPostureView::PairedTeamDtn);
        assert_eq!(active.badge_label, PROXIMITY_BADGE_ACTIVE);
        assert_eq!(active.ttl_remaining_secs, 3_600);
        assert_eq!(
            active.hostname_exposure_warning,
            PROXIMITY_HOSTNAME_EXPOSURE_WARNING
        );
        assert_eq!(
            active.controller_power_disclosure,
            PROXIMITY_CONTROLLER_POWER_DISCLOSURE
        );
        assert_eq!(
            active.oversize_fallback_hint,
            PROXIMITY_OVERSIZE_FALLBACK_HINT
        );
        assert_eq!(active.pairing_sheet, Some(sheet));

        let overridden = ProximityViewModel::for_airgap_override();
        assert!(!overridden.radio_active);
        assert_eq!(overridden.posture, ProximityPostureView::Disabled);
        assert_eq!(overridden.ttl_remaining_secs, 0);
        assert!(overridden.badge_label.is_empty());
        assert!(overridden.pairing_sheet.is_none());
    }

    #[test]
    fn proximity_view_model_active_zero_ttl_and_validate_fail_closed() {
        assert_eq!(
            ProximityViewModel::active(0, None),
            ProximityViewModel::disabled()
        );
        let bad_sheet = ProximityPairingSheet {
            peer_short_fingerprint: "-bad".to_owned(),
            session_ttl_secs: 60,
            foreground_manual_only: true,
        };
        let sanitized = ProximityViewModel::active(60, Some(bad_sheet.clone()));
        assert!(sanitized.is_active_valid());
        assert!(sanitized.pairing_sheet.is_none());
        assert_eq!(sanitized.validate(), Ok(()));
        assert_eq!(ProximityViewModel::disabled().validate(), Ok(()));

        let mut zero_ttl = ProximityViewModel::active(60, None);
        zero_ttl.ttl_remaining_secs = 0;
        assert!(!zero_ttl.is_active_valid());
        assert!(zero_ttl.validate().is_err());

        let mut bad_posture = ProximityViewModel::active(60, None);
        bad_posture.posture = ProximityPostureView::Disabled;
        assert!(!bad_posture.is_active_valid());
        assert!(bad_posture.validate().is_err());

        let mut bad_active_sheet = ProximityViewModel::active(60, None);
        bad_active_sheet.pairing_sheet = Some(bad_sheet);
        assert!(bad_active_sheet.validate().is_err());

        let mut inactive_with_sheet = ProximityViewModel::disabled();
        inactive_with_sheet.pairing_sheet = Some(ProximityPairingSheet {
            peer_short_fingerprint: "ab12cd34".to_owned(),
            session_ttl_secs: 60,
            foreground_manual_only: true,
        });
        assert!(inactive_with_sheet.validate().is_err());
    }

    #[test]
    fn proximity_active_and_validate_enforce_max_ttl_ceiling() {
        let max_ok = ProximityViewModel::active(PROXIMITY_MAX_TTL_SECS, None);
        assert!(max_ok.is_active_valid());
        assert_eq!(max_ok.validate(), Ok(()));

        assert_eq!(
            ProximityViewModel::active(PROXIMITY_MAX_TTL_SECS + 1, None),
            ProximityViewModel::disabled()
        );

        let mut mutated = max_ok;
        mutated.ttl_remaining_secs = PROXIMITY_MAX_TTL_SECS + 1;
        assert!(!mutated.is_active_valid());
        assert!(mutated.validate().is_err());
    }

    #[test]
    fn receipt_prompt_rejects_dot_edges_and_windows_reserved_stems() {
        let valid = AirgapReceiptPrompt {
            receipt_id: "rcpt-01".to_owned(),
            issuer_key_id: "org-key:2026".to_owned(),
            org_mdm_authorized: true,
            expires_in_secs: 300,
        };
        assert_eq!(valid.validate(), Ok(()));
        for bad in [".hidden", "rcpt.", "CON", "NUL.txt", "com1"] {
            assert!(
                AirgapReceiptPrompt {
                    receipt_id: bad.to_owned(),
                    ..valid.clone()
                }
                .validate()
                .is_err(),
                "expected receipt_id rejection for {bad:?}"
            );
            assert!(
                AirgapReceiptPrompt {
                    issuer_key_id: bad.to_owned(),
                    ..valid.clone()
                }
                .validate()
                .is_err(),
                "expected issuer_key_id rejection for {bad:?}"
            );
        }
    }

    #[test]
    fn sanitize_lane_b_strips_ansi_control_and_bidi() {
        let raw = "\x1b[31m+added\x1b[0m\tline\n\x1b]0;spoofed\x07\x1b]8;;https://evil\x1b\\ok\u{202E}rlo\u{200B}zw\x00\u{0085}café";
        assert_eq!(sanitize_lane_b_text(raw), "+added\tline\nokrlozwcafé");
    }

    #[test]
    fn pairing_sheet_validate_fails_closed_on_invalid_fields() {
        let valid = ProximityPairingSheet {
            peer_short_fingerprint: "ab12cd34".to_owned(),
            session_ttl_secs: 3_600,
            foreground_manual_only: true,
        };
        assert_eq!(valid.validate(), Ok(()));
        assert!(
            ProximityPairingSheet {
                foreground_manual_only: false,
                ..valid.clone()
            }
            .validate()
            .is_err()
        );
        assert!(
            ProximityPairingSheet {
                session_ttl_secs: 0,
                ..valid.clone()
            }
            .validate()
            .is_err()
        );
        assert!(
            ProximityPairingSheet {
                session_ttl_secs: 86_401,
                ..valid.clone()
            }
            .validate()
            .is_err()
        );
        assert!(
            ProximityPairingSheet {
                peer_short_fingerprint: "   ".to_owned(),
                ..valid.clone()
            }
            .validate()
            .is_err()
        );
        assert!(
            ProximityPairingSheet {
                peer_short_fingerprint: "ab\x1b[31m".to_owned(),
                ..valid.clone()
            }
            .validate()
            .is_err()
        );
        for bad_fp in [" ab12cd34", "ab12cd34 ", "-ab12cd34"] {
            assert!(
                ProximityPairingSheet {
                    peer_short_fingerprint: bad_fp.to_owned(),
                    ..valid.clone()
                }
                .validate()
                .is_err(),
                "expected rejection for fingerprint {bad_fp:?}"
            );
        }
    }

    #[test]
    fn airgap_receipt_prompt_validate_fails_closed_on_invalid_fields() {
        let valid = AirgapReceiptPrompt {
            receipt_id: "rcpt-01:ab_c.1".to_owned(),
            issuer_key_id: "org-key:2026".to_owned(),
            org_mdm_authorized: true,
            expires_in_secs: 3_600,
        };
        assert_eq!(valid.validate(), Ok(()));
        assert!(
            AirgapReceiptPrompt {
                receipt_id: "   ".to_owned(),
                ..valid.clone()
            }
            .validate()
            .is_err()
        );
        assert!(
            AirgapReceiptPrompt {
                receipt_id: "bad id".to_owned(),
                ..valid.clone()
            }
            .validate()
            .is_err()
        );
        for bad_id in [".", "..", "a..b", "-rcpt"] {
            assert!(
                AirgapReceiptPrompt {
                    receipt_id: bad_id.to_owned(),
                    ..valid.clone()
                }
                .validate()
                .is_err()
            );
            assert!(
                AirgapReceiptPrompt {
                    issuer_key_id: bad_id.to_owned(),
                    ..valid.clone()
                }
                .validate()
                .is_err()
            );
        }
        assert!(
            AirgapReceiptPrompt {
                issuer_key_id: "key\x1b[31m".to_owned(),
                ..valid.clone()
            }
            .validate()
            .is_err()
        );
        assert!(
            AirgapReceiptPrompt {
                issuer_key_id: "a".repeat(129),
                ..valid.clone()
            }
            .validate()
            .is_err()
        );
        assert!(
            AirgapReceiptPrompt {
                expires_in_secs: 0,
                ..valid.clone()
            }
            .validate()
            .is_err()
        );
        assert!(
            AirgapReceiptPrompt {
                expires_in_secs: AirgapReceiptPrompt::MAX_EXPIRES_IN_SECS + 1,
                ..valid
            }
            .validate()
            .is_err()
        );
    }

    #[test]
    fn dtn_spool_hud_from_wire_normalizes_and_fails_closed() {
        assert_eq!(
            DtnTransportMode::from_wire("gatt"),
            Some(DtnTransportMode::Gatt)
        );
        assert_eq!(
            DtnTransportMode::from_wire("l2cap_coc"),
            Some(DtnTransportMode::L2capCoc)
        );
        assert_eq!(DtnTransportMode::from_wire("invalid"), None);
        assert_eq!(DtnTransportMode::Disabled.badge_label(), None);
        assert_eq!(DtnTransportMode::Gatt.badge_label(), Some("GATT"));
        assert_eq!(DtnTransportMode::L2capCoc.badge_label(), Some("L2CAP"));

        assert_eq!(
            DtnSpoolHudView::from_wire(None, 5, 2, 3, 1),
            DtnSpoolHudView::disabled()
        );
        assert_eq!(
            DtnSpoolHudView::from_wire(Some("ble_mesh"), 5, 2, 3, 1),
            DtnSpoolHudView::disabled()
        );
        let l2cap = DtnSpoolHudView::from_wire(Some("l2cap_coc"), 1, 2, 3, 4);
        assert_eq!(l2cap.transport, DtnTransportMode::L2capCoc);
        assert_eq!(l2cap.queued_bundles, 5);
        assert_eq!(
            l2cap.summary_badge().as_deref(),
            Some("[BLE:L2CAP] q=5 ctrl=2 bulk=3 tomb=4")
        );
        let gatt = DtnSpoolHudView::from_wire(Some("gatt"), 8, 1, 2, 0);
        assert_eq!(
            gatt.summary_badge().as_deref(),
            Some("[BLE:GATT] q=8 ctrl=1 bulk=2 tomb=0")
        );
    }

    #[test]
    fn sanitize_lane_b_strips_c1_csi_and_ecma48_string_sequences() {
        let raw = "\u{009B}31mred\x1bP+q544e\x1b\\\x1b_apc\u{009C}\u{009D}0;title\x07safe";
        assert_eq!(sanitize_lane_b_text(raw), "redsafe");
    }

    #[test]
    fn sanitize_lane_b_strips_unicode_tags_and_pairing_rejects_them() {
        assert_eq!(
            sanitize_lane_b_text("ok\u{E0001}hidden\u{E0041}!"),
            "okhidden!"
        );
        let sheet = ProximityPairingSheet {
            peer_short_fingerprint: "ab12\u{E0001}cd34".to_owned(),
            session_ttl_secs: 3_600,
            foreground_manual_only: true,
        };
        assert!(sheet.validate().is_err());
    }

    #[test]
    fn pairing_sheet_rejects_trimmed_control_and_bidi_chars() {
        for bad_fp in ["\nab12cd34\r", "ab12cd34\t", "ab12\u{202E}cd34"] {
            let sheet = ProximityPairingSheet {
                peer_short_fingerprint: bad_fp.to_owned(),
                session_ttl_secs: 3_600,
                foreground_manual_only: true,
            };
            assert!(
                sheet.validate().is_err(),
                "expected rejection for fingerprint {bad_fp:?}"
            );
        }
    }

    #[test]
    fn sanitize_and_pairing_sheet_cover_tags_line_separators_and_fillers() {
        let hostile = "ok\u{E0001}\u{E0041}\u{2028}\u{2029}\u{3164}\u{180E}end";
        assert_eq!(sanitize_lane_b_text(hostile), "okend");
        for bad_ch in [
            '\u{E0001}',
            '\u{E0041}',
            '\u{2028}',
            '\u{2029}',
            '\u{3164}',
            '\u{180E}',
        ] {
            let sheet = ProximityPairingSheet {
                peer_short_fingerprint: format!("ab{bad_ch}cd"),
                session_ttl_secs: 3_600,
                foreground_manual_only: true,
            };
            assert!(
                sheet.validate().is_err(),
                "expected rejection for U+{:04X}",
                bad_ch as u32
            );
        }
    }

    #[test]
    fn receipt_and_pairing_reject_leading_trailing_whitespace_and_oversized_padding() {
        let valid_receipt = AirgapReceiptPrompt {
            receipt_id: "rcpt-01".to_owned(),
            issuer_key_id: "org-key:2026".to_owned(),
            org_mdm_authorized: true,
            expires_in_secs: 600,
        };
        for bad in [
            "\nrcpt-01\r",
            " rcpt-01",
            "rcpt-01\t",
            "\u{2028}rcpt-01",
            "\u{00A0}rcpt-01",
        ] {
            assert!(
                AirgapReceiptPrompt {
                    receipt_id: bad.to_owned(),
                    ..valid_receipt.clone()
                }
                .validate()
                .is_err()
            );
            assert!(
                AirgapReceiptPrompt {
                    issuer_key_id: bad.to_owned(),
                    ..valid_receipt.clone()
                }
                .validate()
                .is_err()
            );
        }

        let valid_sheet = ProximityPairingSheet {
            peer_short_fingerprint: "ab12 cd34".to_owned(),
            session_ttl_secs: 600,
            foreground_manual_only: true,
        };
        assert_eq!(valid_sheet.validate(), Ok(()));
        for bad_fp in [
            format!("{}ab12", " ".repeat(64)),
            "\u{00A0}ab12cd34".to_owned(),
            "\u{3000}ab12cd34".to_owned(),
            "ab12\u{FE0F}cd34".to_owned(),
        ] {
            assert!(
                ProximityPairingSheet {
                    peer_short_fingerprint: bad_fp,
                    ..valid_sheet.clone()
                }
                .validate()
                .is_err()
            );
        }
    }

    #[test]
    fn sanitize_lane_b_handles_malformed_csi_nf_esc_and_variation_selectors() {
        assert_eq!(sanitize_lane_b_text("\x1b[31\n+added"), "\n+added");
        assert_eq!(sanitize_lane_b_text("\x1b(B\x1b#8\x1b%Gclean"), "clean");
        assert_eq!(sanitize_lane_b_text("\x1b Bearer tok999"), " Bearer tok999");
        assert_eq!(sanitize_lane_b_text("\x1bBearer tok999"), "Bearer tok999");
        assert_eq!(sanitize_lane_b_text("\x1b[2 qok\u{009B}0 q!"), "ok!");
        assert_eq!(
            sanitize_lane_b_text("a\u{FE0F}b\u{E0100}c\u{FFF9}d\u{206A}e"),
            "abcde"
        );
    }

    #[test]
    fn proximity_view_model_validate_rejects_spoofed_inactive_fields_and_unsafe_disclosures() {
        assert_eq!(ProximityViewModel::disabled().validate(), Ok(()));
        assert_eq!(ProximityViewModel::active(60, None).validate(), Ok(()));

        let mut spoof_posture = ProximityViewModel::disabled();
        spoof_posture.posture = ProximityPostureView::PairedTeamDtn;
        assert!(spoof_posture.validate().is_err());

        let mut spoof_ttl = ProximityViewModel::disabled();
        spoof_ttl.ttl_remaining_secs = 60;
        assert!(spoof_ttl.validate().is_err());

        let mut spoof_badge = ProximityViewModel::disabled();
        spoof_badge.badge_label = "BLE:ACTIVE".to_owned();
        assert!(spoof_badge.validate().is_err());

        let mut empty_badge = ProximityViewModel::active(60, None);
        empty_badge.badge_label.clear();
        assert!(empty_badge.validate().is_err());

        let mut bidi_badge = ProximityViewModel::active(60, None);
        bidi_badge.badge_label = "BLE:\u{202E}ACTIVE".to_owned();
        assert!(bidi_badge.validate().is_err());

        let mut empty_disc = ProximityViewModel::active(60, None);
        empty_disc.controller_power_disclosure.clear();
        assert!(empty_disc.validate().is_err());

        let mut bidi_disc = ProximityViewModel::active(60, None);
        bidi_disc.hostname_exposure_warning = "OS 0x2A00 \u{202E}warn".to_owned();
        assert!(bidi_disc.validate().is_err());
    }
}
