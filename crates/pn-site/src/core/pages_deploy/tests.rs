use super::*;
use crate::core::http::{parse_https_url, send_http1_over_stream};
use std::io::Write;
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

static TEST_TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

struct LocalTcpTransport;

impl PagesTransport for LocalTcpTransport {
    fn send(&self, req: &HttpRequest<'_>, context: &str) -> Result<String, SiteError> {
        let parsed = parse_https_url(req.url).map_err(SiteError::DeployFailure)?;
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut stream = TcpStream::connect((parsed.host.as_str(), parsed.port))
            .map_err(|e| SiteError::DeployFailure(format!("{context}: {e}")))?;
        let resp = send_http1_over_stream(&mut stream, &parsed, req, deadline)
            .map_err(SiteError::DeployFailure)?;
        if !(200..=299).contains(&resp.status) {
            let raw = String::from_utf8_lossy(&resp.body);
            let redacted = crate::core::http::redact_secret(&raw, req.bearer_token);
            return Err(SiteError::DeployFailure(format!(
                "{context} failed (HTTP {}): {redacted}",
                resp.status
            )));
        }
        String::from_utf8(resp.body)
            .map_err(|_| SiteError::DeployFailure(format!("{context}: non-UTF-8 body")))
    }
}

fn spawn_mock_cf_server(
    responses: Vec<String>,
) -> Result<(u16, thread::JoinHandle<Vec<String>>), SiteError> {
    let listener = TcpListener::bind("127.0.0.1:0")
        .map_err(|e| SiteError::DeployFailure(format!("bind failed: {e}")))?;
    let port = listener
        .local_addr()
        .map_err(|e| SiteError::DeployFailure(format!("local_addr failed: {e}")))?
        .port();
    let handle = thread::spawn(move || {
        let mut seen = Vec::new();
        for body in responses {
            let Ok((mut sock, _)) = listener.accept() else {
                break;
            };
            let _ = sock.set_read_timeout(Some(Duration::from_secs(5)));
            let mut req_buf = Vec::new();
            let mut chunk = [0u8; 4096];
            let mut expected_total: Option<usize> = None;
            while let Ok(n) = sock.read(&mut chunk) {
                if n == 0 {
                    break;
                }
                req_buf.extend_from_slice(&chunk[..n]);
                if expected_total.is_none()
                    && let Some(pos) = req_buf.windows(4).position(|w| w == b"\r\n\r\n")
                {
                    let head = String::from_utf8_lossy(&req_buf[..pos]);
                    let cl = head
                        .lines()
                        .find_map(|l| {
                            let (k, v) = l.split_once(':')?;
                            if k.trim().eq_ignore_ascii_case("content-length") {
                                v.trim().parse::<usize>().ok()
                            } else {
                                None
                            }
                        })
                        .unwrap_or(0);
                    expected_total = Some(pos + 4 + cl);
                }
                if let Some(total) = expected_total
                    && req_buf.len() >= total
                {
                    break;
                }
            }
            seen.push(String::from_utf8_lossy(&req_buf).into_owned());
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
                body.len()
            );
            let _ = sock.write_all(resp.as_bytes());
            let _ = sock.flush();
        }
        seen
    });
    Ok((port, handle))
}

fn to_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push_str(&format!("{b:02x}"));
    }
    out
}

#[test]
fn blake3_matches_official_test_vectors() {
    assert_eq!(
        to_hex(&blake3_hash(b"")),
        "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262"
    );
    assert_eq!(
        to_hex(&blake3_hash(b"abc")),
        "6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85"
    );
    let two_chunks: Vec<u8> = (0..2048).map(|i| (i % 251) as u8).collect();
    assert_eq!(
        to_hex(&blake3_hash(&two_chunks)),
        "e776b6028c7cd22a4d0ba182a8bf62205d2ef576467e838ed6f2529b85fba24a"
    );
}

#[test]
fn base64_matches_rfc4648_vectors() {
    assert_eq!(base64_encode(b""), "");
    assert_eq!(base64_encode(b"f"), "Zg==");
    assert_eq!(base64_encode(b"fo"), "Zm8=");
    assert_eq!(base64_encode(b"foo"), "Zm9v");
    assert_eq!(base64_encode(b"foob"), "Zm9vYg==");
    assert_eq!(base64_encode(b"fooba"), "Zm9vYmE=");
    assert_eq!(base64_encode(b"foobar"), "Zm9vYmFy");
}

#[test]
fn json_helpers_parse_cloudflare_envelopes() -> Result<(), SiteError> {
    let token_body = r#"{"result":{"jwt":"header.payload.sig"},"success":true,"errors":[]}"#;
    json_check_success(token_body, "test")?;
    assert_eq!(
        json_extract_string_field(token_body, "jwt").as_deref(),
        Some("header.payload.sig")
    );

    let missing_body = r#"{"result":["abc123","def456"],"success": true,"errors":[]}"#;
    json_check_success(missing_body, "test")?;
    assert_eq!(
        json_extract_string_array(missing_body, "result")?,
        vec!["abc123".to_owned(), "def456".to_owned()]
    );

    let err_body = r#"{"result":null,"success":false,"errors":[{"message":"bad token"}]}"#;
    assert!(json_check_success(err_body, "test").is_err());
    Ok(())
}

#[test]
fn secret_token_validator_rejects_injection_chars() {
    assert!(validate_secret_token("cf_valid_token-123", "tok").is_ok());
    assert!(validate_secret_token("", "tok").is_err());
    assert!(validate_secret_token("bad\"token", "tok").is_err());
    assert!(validate_secret_token("bad\ntoken", "tok").is_err());
    assert!(validate_secret_token("bad\\token", "tok").is_err());
}

#[test]
fn collect_deploy_bundle_reads_regular_files_and_enforces_size_cap() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = TEST_TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "pn-site-deploy-{}-{nanos}-{seq}",
        std::process::id()
    ));
    let _ = fs::create_dir_all(&dir);
    let idx = dir.join("index.html");
    let _ = fs::write(&idx, b"<html>ok</html>");
    assert!(collect_deploy_bundle(&dir).is_ok());
    assert!(read_regular_asset_capped(&idx, 4).is_err());

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        use std::os::unix::net::UnixListener;
        let outside = dir.join("outside.txt");
        let _ = fs::write(&outside, b"secret");
        let bundle = dir.join("bundle");
        let _ = fs::create_dir_all(&bundle);
        let _ = symlink(&outside, bundle.join("leak.html"));
        assert!(collect_deploy_bundle(&bundle).is_err());

        let link_dir = dir.join("bundle-link");
        let _ = symlink(&bundle, &link_dir);
        assert!(collect_deploy_bundle(&link_dir).is_err());

        let special_bundle = std::env::temp_dir().join(format!("pn-s{}-{seq}", std::process::id()));
        let _ = fs::remove_dir_all(&special_bundle);
        let _ = fs::create_dir_all(&special_bundle);
        let _ = fs::write(special_bundle.join("index.html"), b"<html>ok</html>");
        let sock_path = special_bundle.join("i.s");
        let listener = UnixListener::bind(&sock_path);
        assert!(
            listener.is_ok(),
            "failed to bind test Unix socket at {}: {:?}",
            sock_path.display(),
            listener.as_ref().err()
        );
        let err = collect_deploy_bundle(&special_bundle).err();
        assert!(
            matches!(err, Some(SiteError::SecurityViolation(_))),
            "expected SecurityViolation for Unix socket entry, got {err:?}"
        );
        drop(listener);
        let _ = fs::remove_dir_all(&special_bundle);
    }

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn deploy_pages_five_step_flow_switches_tokens_and_encodes_multipart() -> Result<(), SiteError> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = TEST_TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "pn-site-mock-cf-{}-{nanos}-{seq}",
        std::process::id()
    ));
    fs::create_dir_all(&dir)?;
    fs::write(dir.join("index.html"), b"<html>prangri</html>")?;
    fs::write(
        dir.join("_headers"),
        b"/*\n  X-Content-Type-Options: nosniff\n",
    )?;
    fs::write(dir.join("_redirects"), b"/old /new 301\n")?;

    let bundle = collect_deploy_bundle(&dir)?;
    let only_hash = bundle
        .assets
        .keys()
        .next()
        .cloned()
        .ok_or_else(|| SiteError::DeployFailure("missing asset hash".to_owned()))?;

    let (port, handle) = spawn_mock_cf_server(vec![
        r#"{"result":{"jwt":"upload-jwt-999"},"success":true,"errors":[]}"#.to_owned(),
        format!(r#"{{"result":["{only_hash}"],"success":true,"errors":[]}}"#),
        r#"{"result":null,"success":true,"errors":[]}"#.to_owned(),
        r#"{"result":null,"success":true,"errors":[]}"#.to_owned(),
        r#"{"result":{"id":"dep-42","url":"https://dep-42.prangri.pages.dev"},"success":true,"errors":[]}"#.to_owned(),
    ])?;

    let opts = DeployOptions {
        dir: dir.clone(),
        project: "prangri-dev".to_owned(),
        branch: "main".to_owned(),
        account_id: Some("acct123".to_owned()),
        commit_hash: Some("deadbeef".to_owned()),
        dry_run: false,
    };
    let api_base = format!("https://127.0.0.1:{port}/client/v4");
    let report = deploy_pages_with_transport(
        &opts,
        &bundle,
        &api_base,
        "api-tok-111",
        "acct123",
        &LocalTcpTransport,
    )?;
    assert_eq!(report.uploaded_assets, 1);
    assert_eq!(report.batch_count, 1);
    assert!(report.has_headers);
    assert!(report.has_redirects);
    assert_eq!(report.deployment_id.as_deref(), Some("dep-42"));
    assert_eq!(
        report.deployment_url.as_deref(),
        Some("https://dep-42.prangri.pages.dev")
    );

    let seen = handle
        .join()
        .map_err(|_| SiteError::DeployFailure("mock server panicked".to_owned()))?;
    assert_eq!(seen.len(), 5);
    assert!(seen[0].starts_with(
        "GET /client/v4/accounts/acct123/pages/projects/prangri-dev/upload-token HTTP/1.1"
    ));
    assert!(seen[0].contains("Authorization: Bearer api-tok-111\r\n"));
    assert!(seen[1].starts_with("POST /client/v4/pages/assets/check-missing HTTP/1.1"));
    assert!(seen[1].contains("Authorization: Bearer upload-jwt-999\r\n"));
    assert!(seen[2].starts_with("POST /client/v4/pages/assets/upload HTTP/1.1"));
    assert!(seen[2].contains("Authorization: Bearer upload-jwt-999\r\n"));
    assert!(seen[3].starts_with("POST /client/v4/pages/assets/upsert-hashes HTTP/1.1"));
    assert!(seen[3].contains("Authorization: Bearer upload-jwt-999\r\n"));
    assert!(seen[4].starts_with(
        "POST /client/v4/accounts/acct123/pages/projects/prangri-dev/deployments HTTP/1.1"
    ));
    assert!(seen[4].contains("Authorization: Bearer api-tok-111\r\n"));
    assert!(seen[4].contains("multipart/form-data; boundary="));
    assert!(seen[4].contains("name=\"manifest\"\r\nContent-Type: application/json\r\n\r\n"));
    assert!(seen[4].contains("name=\"branch\"\r\n\r\nmain\r\n"));
    assert!(seen[4].contains("name=\"commit_dirty\"\r\n\r\nfalse\r\n"));
    assert!(seen[4].contains("name=\"commit_hash\"\r\n\r\ndeadbeef\r\n"));
    assert!(seen[4].contains("name=\"_headers\"; filename=\"_headers\""));
    assert!(seen[4].contains("name=\"_redirects\"; filename=\"_redirects\""));

    let bad_opts = DeployOptions {
        project: "../evil".to_owned(),
        ..opts
    };
    assert!(
        deploy_pages_with_transport(
            &bad_opts,
            &bundle,
            &api_base,
            "api-tok-111",
            "acct123",
            &LocalTcpTransport,
        )
        .is_err()
    );

    let _ = fs::remove_dir_all(&dir);
    Ok(())
}
