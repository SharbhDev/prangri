**Author:** Sarvex ☠ Jatasra
**Version:** `0.0.1`
**Status:** Active
**Standard:** ASD-STE100 Issue 9

### Fixed

* Closed HTML5 comment, bogus declaration, and unquoted attribute quote-desync bypasses in `pn-web` and `wave3/pn_web/src/security.sn`.
* Rejected IPv4-compatible IPv6 origins, disallowed NAT64 origins, CR/LF percent escapes, and malformed percent escapes in `pn-web` relay validation.
* Rejected userinfo authorities, backslashes, empty hosts, and invalid ports in `safe_href`, and capped `safe_id` to `128` bytes.
* Terminated WGSL single-line comments on `\r` and rejected equivalent zero-multiply literal stubs in `crates/pn-web/src/wgsl.rs`.
