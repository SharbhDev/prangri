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
    let stem = id
        .split('.')
        .next()
        .unwrap_or(id)
        .trim_end_matches(' ')
        .to_ascii_uppercase();
    matches!(
        stem.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "CONIN$"
            | "CONOUT$"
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

    /// Validates badge label cleanliness and any pending offline receipt fail-closed.
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.badge_label.is_empty()
            || self
                .badge_label
                .chars()
                .any(|c| c.is_control() || is_bidi_or_invisible(c))
        {
            return Err("airgap badge_label must be non-empty without control or invisible chars");
        }
        if let Some(ref receipt) = self.pending_receipt {
            receipt.validate()?;
        }
        Ok(())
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
mod tests;
