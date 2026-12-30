use super::{
    MarkdownContext, extract_attr, rewrite_brand_asset, sanitize_href, sanitize_inline_hero_line,
    sanitize_raw_html_line,
};
use std::collections::BTreeMap;
use std::path::Path;

#[test]
fn sanitize_href_blocks_backslash_bidi_unknown_schemes_and_empty_http_hosts() {
    let routes = BTreeMap::new();
    let versions = BTreeMap::new();
    let icon_fn = |_: &str| "";
    let ctx_with_dir = MarkdownContext {
        repo_root: Path::new("."),
        repo_blob_base: "https://github.com/Tantrh/prangri/blob/main",
        repo_tree_base: "https://github.com/Tantrh/prangri/tree/main",
        source_dir: Some("docs"),
        base_path: "",
        route_map: &routes,
        asset_versions: &versions,
        brand_assets_dir: Path::new("."),
        icon_fn: &icon_fn,
    };
    let ctx_no_dir = MarkdownContext {
        source_dir: None,
        ..ctx_with_dir
    };
    for bad in [
        "//evil.example/phish",
        "/\\evil.example/phish",
        "\\\\evil.example/phish",
        "about:blank",
        "custom-scheme:payload",
        "https://",
        "https://@",
        "https://:80",
        "https://user@prangri.dev/",
        "http:///path",
        "https://[not-ipv6]/",
        "https://[::1]evil.example/",
        "https://[::1]:0/",
        "https://prangri.dev:0/",
        "https://prangri.dev:080/",
        "https://prangri.dev:99999/",
        "https://prangri.dev:abc/",
        "https://prangri.dev:80:443/",
        "https://-bad.example/",
        "https://a..b/",
        "https://bad<host>/",
        "java\u{200b}script:alert(1)",
        "java\u{00ad}script:alert(1)",
        "java\u{3164}script:alert(1)",
        "java\u{fe00}script:alert(1)",
        "java\u{e0041}script:alert(1)",
        "java\u{e0100}script:alert(1)",
        "\u{202e}javascript:alert(1)",
    ] {
        assert_eq!(sanitize_href(bad, &ctx_with_dir), "#", "{bad}");
        assert_eq!(sanitize_href(bad, &ctx_no_dir), "#", "{bad}");
    }
    assert_eq!(
        sanitize_href("https://prangri.dev/docs/", &ctx_no_dir),
        "https://prangri.dev/docs/"
    );
    assert_eq!(
        sanitize_href("https://[2001:db8::1]:8443/docs/", &ctx_no_dir),
        "https://[2001:db8::1]:8443/docs/"
    );
    assert_eq!(sanitize_href("#intro", &ctx_no_dir), "#intro");

    assert_eq!(
        rewrite_brand_asset("../../brand/assets/mark.svg", &ctx_no_dir),
        Some(("mark.svg".to_owned(), "/assets/brand/mark.svg".to_owned()))
    );
    for bad_asset in [
        "brand/assets/sub/mark.svg",
        "brand/assets/mark.svg?x=1",
        "brand/assets/mark.svg#frag",
        "brand/assets/mark\u{202e}.svg",
        "brand/assets/mark\u{fe0f}.svg",
    ] {
        assert_eq!(
            rewrite_brand_asset(bad_asset, &ctx_no_dir),
            None,
            "{bad_asset}"
        );
    }
}

#[test]
fn extract_attr_and_inline_hero_sanitize_decoys_entities_and_external_rel() {
    assert_eq!(
        extract_attr(
            "<a data-href=\"javascript:evil\" title=\"href='x'\" href=\"https://prangri.dev/\">",
            "href"
        ),
        Some("https://prangri.dev/".to_owned())
    );
    assert_eq!(
        extract_attr(
            "<img data-src=\"evil.svg\" src='brand/assets/demo.png' alt=\"Demo\">",
            "src"
        ),
        Some("brand/assets/demo.png".to_owned())
    );
    assert_eq!(
        extract_attr(r#"<a download href="/docs/">x</a>"#, "href").as_deref(),
        Some("/docs/")
    );
    assert_eq!(
        extract_attr(r#"<a title="x"href="/evil">x</a>"#, "href"),
        None
    );

    let routes = BTreeMap::new();
    let versions = BTreeMap::new();
    let icon_fn = |_: &str| "";
    let ctx = MarkdownContext {
        repo_root: Path::new("."),
        repo_blob_base: "https://github.com/Tantrh/prangri/blob/main",
        repo_tree_base: "https://github.com/Tantrh/prangri/tree/main",
        source_dir: None,
        base_path: "",
        route_map: &routes,
        asset_versions: &versions,
        brand_assets_dir: Path::new("."),
        icon_fn: &icon_fn,
    };
    let hero = concat!(
        "A &lt;= B &mdash; C &amp; D &nbsp;",
        "\"raw\" > ",
        "<a data-href=\"javascript:x\" href=\"https://prangri.dev/\">Site</a>"
    );
    let rendered = sanitize_inline_hero_line(hero, &ctx).unwrap_or_default();
    assert!(rendered.contains("A &lt;= B \u{2014} C &amp; D \u{00a0}&quot;raw&quot; &gt; "));
    assert!(
        rendered.contains("<a href=\"https://prangri.dev/\" rel=\"noopener noreferrer\">Site</a>")
    );
    assert!(!rendered.contains("javascript:"));
}

#[test]
fn sanitize_raw_html_enforces_single_tag_bounds_quote_aware_gt_and_media_hygiene() {
    let routes = BTreeMap::new();
    let versions = BTreeMap::new();
    let icon_fn = |_: &str| "";
    let ctx = MarkdownContext {
        repo_root: Path::new("."),
        repo_blob_base: "https://github.com/Tantrh/prangri/blob/main",
        repo_tree_base: "https://github.com/Tantrh/prangri/tree/main",
        source_dir: None,
        base_path: "",
        route_map: &routes,
        asset_versions: &versions,
        brand_assets_dir: Path::new("."),
        icon_fn: &icon_fn,
    };

    for smuggled in [
        r#"<p align="center"><script>alert(1)</script></p>"#,
        r#"<source srcset="brand/assets/mark.svg"><script>alert(1)</script>"#,
        r#"<img src="brand/assets/mark.svg" alt="ok"><script>alert(1)</script>"#,
    ] {
        let out = sanitize_raw_html_line(smuggled, &ctx);
        assert!(
            !out.contains("<script>"),
            "unquoted script leaked for {smuggled:?}: {out:?}"
        );
        assert!(
            out.contains("&lt;script&gt;"),
            "expected escaped script for {smuggled:?}: {out:?}"
        );
    }

    let single_p = sanitize_raw_html_line(
        r#"<p align="center"><sub>Verified: <strong><code>23/23</code></strong> · <a href="https://prangri.dev/">docs</a></sub></p>"#,
        &ctx,
    );
    assert_eq!(
        single_p,
        "<div class=\"md-figure\"><sub>Verified: <strong><code>23/23</code></strong> · <a href=\"https://prangri.dev/\" rel=\"noopener noreferrer\">docs</a></sub></div>"
    );

    let bad_media = sanitize_raw_html_line(
        "<source srcset=\"brand/assets/mark.svg\" media=\"(prefers-color-scheme: dark)\u{202E}\">",
        &ctx,
    );
    assert_eq!(bad_media, r#"<source srcset="/assets/brand/mark.svg">"#);

    let cf_media = sanitize_raw_html_line(
        "<source srcset=\"brand/assets/mark.svg\" media=\"(prefers-color-scheme: dark)\u{1BCA0}\">",
        &ctx,
    );
    assert_eq!(cf_media, r#"<source srcset="/assets/brand/mark.svg">"#);

    let quoted = sanitize_inline_hero_line(
        r#"<a title="1 > 2" href="https://prangri.dev/">ok</a>"#,
        &ctx,
    );
    assert_eq!(
        quoted.as_deref(),
        Some(r#"<a href="https://prangri.dev/" rel="noopener noreferrer">ok</a>"#)
    );
}
