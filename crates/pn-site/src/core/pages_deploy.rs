use crate::core::error::SiteError;
use crate::core::http::{
    HttpRequest, HttpsClient, MAX_ERROR_BODY_CHARS, Method, MultipartPart, encode_multipart_form,
    validate_url_path_segment,
};
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs::{self, OpenOptions};
use std::io::Read;
use std::path::{Path, PathBuf};

mod hash;
mod json;

pub use hash::{base64_encode, blake3_hash, hash_pages_asset};
use json::{
    encode_hashes_json, encode_manifest_json, encode_upload_batch_json, json_check_success,
    json_extract_string_array, json_extract_string_field,
};

const CF_API_BASE: &str = "https://api.cloudflare.com/client/v4";
const USER_AGENT: &str = concat!("pn-site/", env!("CARGO_PKG_VERSION"));
const MAX_FILES: usize = 20_000;
const MAX_BUNDLE_DEPTH: usize = 32;
const MAX_BUNDLE_SCAN_ENTRIES: usize = 32_768;
const MAX_ASSET_BYTES: u64 = 25 * 1024 * 1024;
const MAX_BATCH_BYTES: usize = 12 * 1024 * 1024;
const MAX_BATCH_ITEMS: usize = 500;

#[derive(Debug, Clone)]
pub struct DeployOptions {
    pub dir: PathBuf,
    pub project: String,
    pub branch: String,
    pub account_id: Option<String>,
    pub commit_hash: Option<String>,
    pub dry_run: bool,
}

#[derive(Debug, Clone)]
pub struct DeployReport {
    pub project: String,
    pub branch: String,
    pub dry_run: bool,
    pub total_files: usize,
    pub unique_assets: usize,
    pub uploaded_assets: usize,
    pub batch_count: usize,
    pub has_headers: bool,
    pub has_redirects: bool,
    pub deployment_id: Option<String>,
    pub deployment_url: Option<String>,
}

#[derive(Debug, Clone)]
pub struct AssetPayload {
    pub key: String,
    pub content_type: &'static str,
    pub value_base64: String,
    pub json_len: usize,
}

#[derive(Debug, Clone)]
pub struct DeployBundle {
    pub manifest: BTreeMap<String, String>,
    pub assets: BTreeMap<String, AssetPayload>,
    pub headers_path: Option<PathBuf>,
    pub redirects_path: Option<PathBuf>,
}

pub fn content_type_for_path(rel_path: &str) -> &'static str {
    let ext = Path::new(rel_path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "application/javascript; charset=utf-8",
        "wasm" => "application/wasm",
        "json" => "application/json; charset=utf-8",
        "xml" => "application/xml; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "ico" => "image/x-icon",
        "txt" => "text/plain; charset=utf-8",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        _ => "application/octet-stream",
    }
}

#[cfg(unix)]
const fn unix_o_nofollow() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios"
    ))]
    {
        0x0100
    }
    #[cfg(all(target_os = "linux", any(target_arch = "aarch64", target_arch = "arm")))]
    {
        0o100000
    }
    #[cfg(all(
        target_os = "linux",
        not(any(target_arch = "aarch64", target_arch = "arm"))
    ))]
    {
        0x2_0000
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios",
        target_os = "linux"
    )))]
    {
        0
    }
}

#[cfg(unix)]
const fn unix_o_nonblock() -> i32 {
    #[cfg(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios"
    ))]
    {
        0x0004
    }
    #[cfg(target_os = "linux")]
    {
        0x0800
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "freebsd",
        target_os = "openbsd",
        target_os = "netbsd",
        target_os = "ios",
        target_os = "linux"
    )))]
    {
        0
    }
}

fn read_regular_asset_capped(path: &Path, max_bytes: u64) -> Result<Vec<u8>, SiteError> {
    let meta = fs::symlink_metadata(path)?;
    if meta.file_type().is_symlink() || !meta.file_type().is_file() {
        return Err(SiteError::SecurityViolation(format!(
            "Deploy asset '{}' must be a regular non-symlink file.",
            path.display()
        )));
    }
    let mut opts = OpenOptions::new();
    opts.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(unix_o_nofollow() | unix_o_nonblock());
    }
    let file = opts.open(path)?;
    let fmeta = file.metadata()?;
    if !fmeta.file_type().is_file() {
        return Err(SiteError::SecurityViolation(format!(
            "Deploy asset '{}' is not a regular file.",
            path.display()
        )));
    }
    if fmeta.len() > max_bytes {
        return Err(SiteError::BudgetExceeded(format!(
            "Deploy asset '{}' exceeds {max_bytes} byte limit.",
            path.display()
        )));
    }
    let mut buf = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut buf)?;
    if buf.len() as u64 > max_bytes {
        return Err(SiteError::BudgetExceeded(format!(
            "Deploy asset '{}' exceeds {max_bytes} byte limit.",
            path.display()
        )));
    }
    Ok(buf)
}

fn walk_bundle_files(
    root: &Path,
    dir: &Path,
    depth: usize,
    visited: &mut usize,
    files: &mut Vec<(String, PathBuf)>,
) -> Result<(), SiteError> {
    if depth > MAX_BUNDLE_DEPTH {
        return Err(SiteError::BudgetExceeded(format!(
            "Deploy bundle directory depth exceeded {MAX_BUNDLE_DEPTH} at '{}'.",
            dir.display()
        )));
    }
    let mut entries = Vec::new();
    for entry in fs::read_dir(dir)? {
        if *visited >= MAX_BUNDLE_SCAN_ENTRIES {
            return Err(SiteError::BudgetExceeded(format!(
                "Deploy bundle scan exceeded {MAX_BUNDLE_SCAN_ENTRIES} entries at '{}'.",
                dir.display()
            )));
        }
        *visited += 1;
        entries.push(entry?);
    }
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        let meta = fs::symlink_metadata(&path)?;
        if meta.file_type().is_symlink() {
            return Err(SiteError::SecurityViolation(format!(
                "Deploy bundle entry '{}' must not be a symlink.",
                path.display()
            )));
        }
        if meta.file_type().is_dir() {
            walk_bundle_files(root, &path, depth + 1, visited, files)?;
        } else if meta.file_type().is_file() {
            let rel = path
                .strip_prefix(root)
                .map_err(|_| SiteError::DeployFailure("Failed to strip bundle root.".to_owned()))?
                .to_string_lossy()
                .replace('\\', "/");
            files.push((rel, path));
        }
    }
    Ok(())
}

pub fn collect_deploy_bundle(dir: &Path) -> Result<DeployBundle, SiteError> {
    let dir_meta = fs::symlink_metadata(dir).map_err(|_| {
        SiteError::InvalidInput(format!(
            "Deploy directory '{}' does not exist.",
            dir.display()
        ))
    })?;
    if dir_meta.file_type().is_symlink() || !dir_meta.file_type().is_dir() {
        return Err(SiteError::SecurityViolation(format!(
            "Deploy directory '{}' must be a regular non-symlink directory.",
            dir.display()
        )));
    }
    let mut files = Vec::new();
    let mut visited = 0usize;
    walk_bundle_files(dir, dir, 0, &mut visited, &mut files)?;

    let mut manifest = BTreeMap::new();
    let mut assets = BTreeMap::new();
    let mut headers_path = None;
    let mut redirects_path = None;

    for (rel, path) in files {
        if rel == "_headers" {
            headers_path = Some(path);
            continue;
        }
        if rel == "_redirects" {
            redirects_path = Some(path);
            continue;
        }
        let bytes = read_regular_asset_capped(&path, MAX_ASSET_BYTES)?;
        let (key, value_base64) = hash_pages_asset(&bytes, &rel);
        let content_type = content_type_for_path(&rel);
        let manifest_key = format!("/{rel}");
        manifest.insert(manifest_key, key.clone());
        assets.entry(key.clone()).or_insert_with(|| {
            let json_len = key.len() + value_base64.len() + content_type.len() + 80;
            AssetPayload {
                key,
                content_type,
                value_base64,
                json_len,
            }
        });
    }

    if manifest.is_empty() {
        return Err(SiteError::DeployFailure(
            "Deploy bundle contains zero static files.".to_owned(),
        ));
    }
    if manifest.len() > MAX_FILES {
        return Err(SiteError::DeployFailure(format!(
            "Deploy bundle has {} files, exceeding Cloudflare Pages limit of {MAX_FILES}.",
            manifest.len()
        )));
    }

    Ok(DeployBundle {
        manifest,
        assets,
        headers_path,
        redirects_path,
    })
}

fn plan_upload_batches<'a>(
    assets: &'a BTreeMap<String, AssetPayload>,
    missing: &BTreeSet<String>,
) -> Vec<Vec<&'a AssetPayload>> {
    let mut batches: Vec<Vec<&'a AssetPayload>> = Vec::new();
    let mut current: Vec<&'a AssetPayload> = Vec::new();
    let mut current_bytes = 2usize;

    for (key, payload) in assets {
        if !missing.contains(key) {
            continue;
        }
        if !current.is_empty()
            && (current.len() >= MAX_BATCH_ITEMS
                || current_bytes + payload.json_len + 1 > MAX_BATCH_BYTES)
        {
            batches.push(current);
            current = Vec::new();
            current_bytes = 2;
        }
        current_bytes += payload.json_len + 1;
        current.push(payload);
    }
    if !current.is_empty() {
        batches.push(current);
    }
    batches
}

fn validate_secret_token(token: &str, label: &str) -> Result<(), SiteError> {
    crate::core::http::validate_secret_token(token, label).map_err(SiteError::DeployFailure)
}

trait PagesTransport {
    fn send(&self, req: &HttpRequest<'_>, context: &str) -> Result<String, SiteError>;
}

impl PagesTransport for HttpsClient {
    fn send(&self, req: &HttpRequest<'_>, context: &str) -> Result<String, SiteError> {
        self.send_https(req, context)
            .map_err(SiteError::DeployFailure)
    }
}

fn deploy_pages_with_transport(
    opts: &DeployOptions,
    bundle: &DeployBundle,
    api_base: &str,
    api_token: &str,
    account_id: &str,
    transport: &dyn PagesTransport,
) -> Result<DeployReport, SiteError> {
    validate_secret_token(api_token, "CLOUDFLARE_API_TOKEN")?;
    validate_url_path_segment(account_id, "CLOUDFLARE_ACCOUNT_ID")
        .map_err(SiteError::DeployFailure)?;
    validate_url_path_segment(&opts.project, "--project").map_err(SiteError::CliUsage)?;

    let total_files = bundle.manifest.len();
    let unique_assets = bundle.assets.len();
    let all_hashes: BTreeSet<String> = bundle.assets.keys().cloned().collect();

    // Step 1: Acquire short-lived Pages upload JWT.
    let token_url = format!(
        "{api_base}/accounts/{account_id}/pages/projects/{}/upload-token",
        opts.project
    );
    let token_body = transport.send(
        &HttpRequest {
            method: Method::Get,
            url: &token_url,
            bearer_token: api_token,
            content_type: None,
            body: b"",
            user_agent: USER_AGENT,
        },
        "GET upload-token",
    )?;
    json_check_success(&token_body, "GET upload-token")?;
    let upload_jwt = json_extract_string_field(&token_body, "jwt").ok_or_else(|| {
        SiteError::DeployFailure("GET upload-token response missing 'jwt' field.".to_owned())
    })?;
    validate_secret_token(&upload_jwt, "upload JWT")?;

    // Step 2: Check which asset hashes are missing on Cloudflare's edge.
    let check_payload = encode_hashes_json(all_hashes.iter().cloned());
    let check_url = format!("{api_base}/pages/assets/check-missing");
    let check_body = transport.send(
        &HttpRequest {
            method: Method::Post,
            url: &check_url,
            bearer_token: &upload_jwt,
            content_type: Some("application/json"),
            body: check_payload.as_bytes(),
            user_agent: USER_AGENT,
        },
        "POST check-missing",
    )?;
    json_check_success(&check_body, "POST check-missing")?;
    let missing_vec = json_extract_string_array(&check_body, "result")?;
    let missing: BTreeSet<String> = missing_vec.into_iter().collect();

    // Step 3: Upload missing assets in bounded JSON batches.
    let batches = plan_upload_batches(&bundle.assets, &missing);
    let mut uploaded_assets = 0usize;
    let upload_url = format!("{api_base}/pages/assets/upload");
    for batch in &batches {
        let batch_json = encode_upload_batch_json(batch);
        let upload_body = transport.send(
            &HttpRequest {
                method: Method::Post,
                url: &upload_url,
                bearer_token: &upload_jwt,
                content_type: Some("application/json"),
                body: batch_json.as_bytes(),
                user_agent: USER_AGENT,
            },
            "POST assets/upload",
        )?;
        json_check_success(&upload_body, "POST assets/upload")?;
        uploaded_assets += batch.len();
    }

    // Step 4: Register all hashes in the project asset ledger.
    let upsert_url = format!("{api_base}/pages/assets/upsert-hashes");
    let upsert_body = transport.send(
        &HttpRequest {
            method: Method::Post,
            url: &upsert_url,
            bearer_token: &upload_jwt,
            content_type: Some("application/json"),
            body: check_payload.as_bytes(),
            user_agent: USER_AGENT,
        },
        "POST upsert-hashes",
    )?;
    json_check_success(&upsert_body, "POST upsert-hashes")?;

    // Step 5: Create the Pages deployment with manifest and edge config files.
    let manifest_json = encode_manifest_json(&bundle.manifest);
    let headers_bytes = match &bundle.headers_path {
        Some(path) => Some(read_regular_asset_capped(path, MAX_ASSET_BYTES)?),
        None => None,
    };
    let redirects_bytes = match &bundle.redirects_path {
        Some(path) => Some(read_regular_asset_capped(path, MAX_ASSET_BYTES)?),
        None => None,
    };

    let mut parts = vec![
        MultipartPart {
            name: "manifest",
            filename: None,
            content_type: Some("application/json"),
            data: manifest_json.as_bytes(),
        },
        MultipartPart {
            name: "branch",
            filename: None,
            content_type: None,
            data: opts.branch.as_bytes(),
        },
        MultipartPart {
            name: "commit_dirty",
            filename: None,
            content_type: None,
            data: b"false",
        },
    ];
    if let Some(sha) = &opts.commit_hash
        && !sha.trim().is_empty()
    {
        parts.push(MultipartPart {
            name: "commit_hash",
            filename: None,
            content_type: None,
            data: sha.trim().as_bytes(),
        });
    }
    if let Some(bytes) = &headers_bytes {
        parts.push(MultipartPart {
            name: "_headers",
            filename: Some("_headers"),
            content_type: Some("text/plain"),
            data: bytes,
        });
    }
    if let Some(bytes) = &redirects_bytes {
        parts.push(MultipartPart {
            name: "_redirects",
            filename: Some("_redirects"),
            content_type: Some("text/plain"),
            data: bytes,
        });
    }

    let (multipart_ct, multipart_body) =
        encode_multipart_form(&parts).map_err(SiteError::DeployFailure)?;
    let deploy_url = format!(
        "{api_base}/accounts/{account_id}/pages/projects/{}/deployments",
        opts.project
    );
    let deploy_body = transport.send(
        &HttpRequest {
            method: Method::Post,
            url: &deploy_url,
            bearer_token: api_token,
            content_type: Some(&multipart_ct),
            body: &multipart_body,
            user_agent: USER_AGENT,
        },
        "POST deployments",
    )?;
    json_check_success(&deploy_body, "POST deployments")?;

    Ok(DeployReport {
        project: opts.project.clone(),
        branch: opts.branch.clone(),
        dry_run: false,
        total_files,
        unique_assets,
        uploaded_assets,
        batch_count: batches.len(),
        has_headers: bundle.headers_path.is_some(),
        has_redirects: bundle.redirects_path.is_some(),
        deployment_id: json_extract_string_field(&deploy_body, "id"),
        deployment_url: json_extract_string_field(&deploy_body, "url"),
    })
}

pub fn deploy_pages(opts: &DeployOptions) -> Result<DeployReport, SiteError> {
    if opts.project.trim().is_empty() {
        return Err(SiteError::CliUsage(
            "deploy requires non-empty '--project <name>'.".to_owned(),
        ));
    }
    validate_url_path_segment(&opts.project, "--project").map_err(SiteError::CliUsage)?;
    if opts.branch.trim().is_empty() {
        return Err(SiteError::CliUsage(
            "deploy requires non-empty '--branch <name>'.".to_owned(),
        ));
    }

    let bundle = collect_deploy_bundle(&opts.dir)?;
    let total_files = bundle.manifest.len();
    let unique_assets = bundle.assets.len();
    let all_hashes: BTreeSet<String> = bundle.assets.keys().cloned().collect();

    if opts.dry_run {
        let batches = plan_upload_batches(&bundle.assets, &all_hashes);
        return Ok(DeployReport {
            project: opts.project.clone(),
            branch: opts.branch.clone(),
            dry_run: true,
            total_files,
            unique_assets,
            uploaded_assets: 0,
            batch_count: batches.len(),
            has_headers: bundle.headers_path.is_some(),
            has_redirects: bundle.redirects_path.is_some(),
            deployment_id: None,
            deployment_url: None,
        });
    }

    let api_token = env::var("CLOUDFLARE_API_TOKEN").map_err(|_| {
        SiteError::DeployFailure("CLOUDFLARE_API_TOKEN environment variable is not set.".to_owned())
    })?;
    validate_secret_token(&api_token, "CLOUDFLARE_API_TOKEN")?;

    let account_id = match &opts.account_id {
        Some(id) if !id.trim().is_empty() => id.trim().to_owned(),
        _ => env::var("CLOUDFLARE_ACCOUNT_ID").map_err(|_| {
            SiteError::DeployFailure(
                "CLOUDFLARE_ACCOUNT_ID environment variable is not set.".to_owned(),
            )
        })?,
    };
    if account_id.trim().is_empty() {
        return Err(SiteError::DeployFailure(
            "CLOUDFLARE_ACCOUNT_ID is empty.".to_owned(),
        ));
    }

    let client = HttpsClient::new().map_err(SiteError::DeployFailure)?;
    deploy_pages_with_transport(
        opts,
        &bundle,
        CF_API_BASE,
        &api_token,
        account_id.trim(),
        &client,
    )
}

#[cfg(test)]
mod tests;
