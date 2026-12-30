//! Relay origin validation and the worker policy header.

use super::*;

pub(super) fn is_valid_port(port: &str) -> bool {
    !port.is_empty()
        && !port.starts_with('0')
        && port.len() <= 5
        && port.bytes().all(|b| b.is_ascii_digit())
        && port.parse::<u16>().is_ok_and(|p| p >= 1)
}

pub(super) fn is_numeric_or_hex_ipv4_label(label: &str) -> bool {
    let bytes = label.as_bytes();
    if bytes.is_empty() {
        return false;
    }
    if bytes.iter().all(u8::is_ascii_digit) {
        return true;
    }
    bytes.len() >= 2
        && bytes[0] == b'0'
        && matches!(bytes[1], b'x' | b'X')
        && bytes[2..].iter().all(u8::is_ascii_hexdigit)
}

pub(super) fn is_valid_hostname(host: &str) -> bool {
    if host.is_empty() || host.len() > 253 {
        return false;
    }
    let mut last_label = "";
    for label in host.split('.') {
        if label.is_empty()
            || label.len() > 63
            || label.starts_with('-')
            || label.ends_with('-')
            || !label
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            return false;
        }
        last_label = label;
    }
    !is_numeric_or_hex_ipv4_label(last_label)
}

pub(super) fn is_allowed_relay_ipv6(addr: core::net::Ipv6Addr) -> bool {
    let segs = addr.segments();
    let is_link_local = (segs[0] & 0xffc0) == 0xfe80;
    let is_ipv4_compat = !addr.is_loopback() && segs[..6] == [0; 6];
    let is_siit_translated = segs[..6] == [0, 0, 0, 0, 0xffff, 0];
    let is_local_nat64 = segs[0] == 0x0064 && segs[1] == 0xff9b && segs[2] == 0x0001;
    let is_teredo = segs[0] == 0x2001 && segs[1] == 0x0000;
    let is_nat64_disallowed = segs[..6] == [0x0064, 0xff9b, 0, 0, 0, 0] && {
        let [a, b] = segs[6].to_be_bytes();
        let [c, d] = segs[7].to_be_bytes();
        !is_allowed_relay_ipv4(core::net::Ipv4Addr::new(a, b, c, d))
    };
    let is_6to4_disallowed = segs[0] == 0x2002 && {
        let [a, b] = segs[1].to_be_bytes();
        let [c, d] = segs[2].to_be_bytes();
        !is_allowed_relay_ipv4(core::net::Ipv4Addr::new(a, b, c, d))
    };
    !addr.is_unspecified()
        && !is_link_local
        && !addr.is_multicast()
        && addr.to_ipv4_mapped().is_none()
        && !is_ipv4_compat
        && !is_siit_translated
        && !is_local_nat64
        && !is_teredo
        && !is_nat64_disallowed
        && !is_6to4_disallowed
}

pub(super) fn is_allowed_relay_ipv4(addr: core::net::Ipv4Addr) -> bool {
    !addr.is_unspecified() && !addr.is_link_local() && !addr.is_multicast() && !addr.is_broadcast()
}

pub(super) fn is_dot_dot_segment(seg: &str) -> bool {
    seg == ".."
        || seg.eq_ignore_ascii_case("%2e%2e")
        || seg.eq_ignore_ascii_case(".%2e")
        || seg.eq_ignore_ascii_case("%2e.")
}

pub(super) fn has_unsafe_relay_suffix(rest: &str) -> bool {
    if rest.starts_with("//") {
        return true;
    }
    let path = rest.split_once('?').map_or(rest, |(p, _)| p);
    if path.split('/').any(is_dot_dot_segment) {
        return true;
    }
    let bytes = rest.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len()
                || !bytes[i + 1].is_ascii_hexdigit()
                || !bytes[i + 2].is_ascii_hexdigit()
            {
                return true;
            }
            let code = &bytes[i + 1..i + 3];
            if code.eq_ignore_ascii_case(b"00")
                || code.eq_ignore_ascii_case(b"0a")
                || code.eq_ignore_ascii_case(b"0d")
                || code.eq_ignore_ascii_case(b"2f")
                || code.eq_ignore_ascii_case(b"5c")
            {
                return true;
            }
            i += 3;
            continue;
        }
        i += 1;
    }
    false
}

pub(super) fn is_valid_relay_origin(origin: &str) -> bool {
    if origin.is_empty()
        || origin.len() > MAX_RELAY_ORIGIN_BYTES
        || !origin.bytes().all(|b| (0x21..=0x7E).contains(&b))
        || origin.bytes().any(|b| {
            matches!(
                b,
                b';' | b'*' | b',' | b'\'' | b'"' | b'\\' | b'@' | b'?' | b'#'
            )
        })
    {
        return false;
    }
    let Some((scheme, authority)) = origin.split_once("://") else {
        return false;
    };
    if authority.is_empty() || authority.contains('/') {
        return false;
    }
    let (host, port_opt) = if let Some(after_open) = authority.strip_prefix('[') {
        let Some((ipv6, tail)) = after_open.split_once(']') else {
            return false;
        };
        let Ok(addr) = ipv6.parse::<core::net::Ipv6Addr>() else {
            return false;
        };
        if !is_allowed_relay_ipv6(addr) {
            return false;
        }
        let port_opt = if tail.is_empty() {
            None
        } else if let Some(port) = tail.strip_prefix(':') {
            Some(port)
        } else {
            return false;
        };
        (ipv6, port_opt)
    } else if let Some((h, p)) = authority.split_once(':') {
        if p.contains(':') {
            return false;
        }
        (h, Some(p))
    } else {
        (authority, None)
    };
    if let Some(port) = port_opt
        && !is_valid_port(port)
    {
        return false;
    }
    match scheme {
        "https" | "wss" => {
            if authority.starts_with('[') {
                true
            } else if let Ok(ipv4) = host.parse::<core::net::Ipv4Addr>() {
                is_allowed_relay_ipv4(ipv4)
            } else {
                is_valid_hostname(host)
            }
        }
        "http" | "ws" => host == "127.0.0.1",
        _ => false,
    }
}

/// Builds the Dedicated Worker CSP header scoped strictly to validated relay origins.
pub fn worker_csp(relay_origins: &[&str]) -> Result<String, WebErrorCode> {
    if relay_origins.len() > MAX_RELAY_ALLOWLIST_ORIGINS {
        return Err(WebErrorCode::RelayConnectBlocked);
    }
    let mut csp = String::from("default-src 'none'; connect-src 'self'");
    let mut seen: Vec<&str> = Vec::with_capacity(relay_origins.len());
    for &origin in relay_origins {
        if !is_valid_relay_origin(origin) {
            return Err(WebErrorCode::RelayConnectBlocked);
        }
        if !seen
            .iter()
            .any(|existing| existing.eq_ignore_ascii_case(origin))
        {
            seen.push(origin);
            csp.push(' ');
            csp.push_str(origin);
        }
    }
    Ok(csp)
}
