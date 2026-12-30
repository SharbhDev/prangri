use super::*;

#[test]
fn changelog_rss_truncates_at_1200_chars_and_emits_rfc2822_pubdate() {
    let long_body = "x".repeat(1500);
    let md = format!("## [0.0.1] - 2026-12-25\n{long_body}\n");
    let resolver = UrlResolver {
        origin: "https://prangri.dev".to_owned(),
        base_path: String::new(),
        asset_versions: BTreeMap::new(),
    };
    let xml = build_changelog_rss(
        "Prangri Changelog",
        "Release feed.",
        &md,
        "https://github.com/Tantrh/prangri/blob/main/CHANGELOG.md",
        &resolver,
        "0.0.1",
        "prangri-changelog",
    );
    assert!(xml.contains("<pubDate>Fri, 25 Dec 2026 00:00:00 +0000</pubDate>"));
    assert!(xml.contains("prangri-changelog-0-[0.0.1]---2026-12-25"));
    let start = xml.rfind("<description>").map(|i| i + 13).unwrap_or(0);
    let end = xml[start..].find("</description>").unwrap_or(0);
    assert_eq!(xml[start..start + end].chars().count(), 1200);
    assert!(xml[start..start + end].ends_with("..."));
}

#[test]
fn cloudflare_headers_mark_hashed_css_stems_immutable() {
    for stem in [
        "/assets/site.*",
        "/assets/nx.*",
        "/assets/studio.*",
        "/assets/interactive.*",
        "/assets/flagship.*",
    ] {
        let block = format!(
            "{stem}\n  ! Cache-Control\n  Cache-Control: public, max-age=31536000, immutable"
        );
        assert!(
            CLOUDFLARE_HEADERS.contains(&block),
            "missing immutable header rule for {stem}"
        );
    }
}
