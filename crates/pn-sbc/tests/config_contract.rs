//! Contract tests for the fail-closed on-device kiosk configuration (`#319`).

use std::fs;
use std::path::PathBuf;

use pn_sbc::{
    ConfigError, MAX_CONFIG_BYTES, SbcDeviceConfig, SbcFormat, SbcFormatPreference, SbcResolution,
    SbcThemeId,
};

fn parse(text: &str) -> Result<SbcDeviceConfig, ConfigError> {
    SbcDeviceConfig::parse(text.as_bytes())
}

/// Scratch directory that drop removes.
struct Scratch(PathBuf);

impl Scratch {
    fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("pn-sbc-config-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        if let Err(err) = fs::create_dir_all(&dir) {
            panic!("scratch dir: {err}");
        }
        Self(dir)
    }

    fn file(&self, name: &str, bytes: &[u8]) -> PathBuf {
        let path = self.0.join(name);
        if let Err(err) = fs::write(&path, bytes) {
            panic!("scratch file: {err}");
        }
        path
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn empty_input_yields_the_documented_defaults() {
    let Ok(cfg) = parse("") else {
        panic!("empty config must parse");
    };
    assert_eq!(cfg, SbcDeviceConfig::default());
    assert_eq!(cfg.theme, SbcThemeId::PrangriDark);
    assert!(!cfg.cvd_safe);
    assert_eq!(
        cfg.resolution,
        SbcResolution::Fixed {
            width: 1280,
            height: 720
        }
    );
    assert_eq!(cfg.format, SbcFormatPreference::Auto);
}

#[test]
fn every_key_overrides_its_default() {
    let text = "# kiosk\r\n\ttheme = hc-light\r\ncvd=on\n\nresolution = 800x480\nformat = rgb565\n";
    let Ok(cfg) = parse(text) else {
        panic!("valid config must parse");
    };
    assert_eq!(cfg.theme, SbcThemeId::HcLight);
    assert!(cfg.cvd_safe);
    assert_eq!(
        cfg.resolution,
        SbcResolution::Fixed {
            width: 800,
            height: 480
        }
    );
    assert_eq!(cfg.format, SbcFormatPreference::Rgb565);
}

#[test]
fn auto_resolution_and_strict_c8_are_accepted() {
    let Ok(cfg) = parse("resolution = auto\nformat = c8\ncvd = off\n") else {
        panic!("valid config must parse");
    };
    assert_eq!(cfg.resolution, SbcResolution::Auto);
    assert_eq!(cfg.resolution.requested_mode(), (0, 0));
    assert_eq!(cfg.format, SbcFormatPreference::C8);
}

#[test]
fn format_preference_maps_to_the_forced_scanout_format() {
    assert_eq!(SbcFormatPreference::Auto.forced(), None);
    assert_eq!(SbcFormatPreference::C8.forced(), Some(SbcFormat::C8));
    assert_eq!(
        SbcFormatPreference::Rgb565.forced(),
        Some(SbcFormat::Rgb565)
    );
}

#[test]
fn every_theme_slug_is_accepted() {
    for theme in pn_sbc::ALL_THEMES {
        let Ok(cfg) = parse(&format!("theme = {}\n", theme.slug())) else {
            panic!("theme {} must parse", theme.slug());
        };
        assert_eq!(cfg.theme, theme);
    }
}

#[test]
fn unknown_and_duplicate_keys_fail_closed_with_the_line_number() {
    assert_eq!(
        parse("cvd = on\nshell = /bin/sh\n"),
        Err(ConfigError::UnknownKey { line: 2 })
    );
    assert_eq!(
        parse("Theme = hc-dark\n"),
        Err(ConfigError::UnknownKey { line: 1 })
    );
    assert_eq!(
        parse("cvd = on\n# c\ncvd = off\n"),
        Err(ConfigError::DuplicateKey {
            line: 3,
            key: "cvd"
        })
    );
}

#[test]
fn malformed_lines_fail_closed() {
    for text in ["theme\n", "[display]\n", "theme: hc-dark\n"] {
        assert_eq!(
            parse(text),
            Err(ConfigError::Syntax { line: 1 }),
            "{text:?}"
        );
    }
}

#[test]
fn invalid_values_fail_closed() {
    for (key, value) in [
        ("theme", ""),
        ("theme", "hc-dark # trailing"),
        ("theme", "HC-DARK"),
        ("theme", "nope"),
        ("cvd", "true"),
        ("cvd", "1"),
        ("format", "xrgb8888"),
        ("format", ""),
        ("resolution", "1280"),
        ("resolution", "1280x"),
        ("resolution", "x720"),
        ("resolution", "0x0"),
        ("resolution", "31x720"),
        ("resolution", "1280x31"),
        ("resolution", "1921x1080"),
        ("resolution", "1920x1081"),
        ("resolution", "01280x720"),
        ("resolution", "+1280x720"),
        ("resolution", "1280 x 720"),
        ("resolution", "1280x720x60"),
        ("resolution", "4294968576x720"),
    ] {
        assert_eq!(
            parse(&format!("{key} = {value}\n")),
            Err(ConfigError::InvalidValue { line: 1, key }),
            "{key} = {value:?}"
        );
    }
}

#[test]
fn oversize_and_non_printable_input_fails_closed() {
    let oversize = vec![b'\n'; MAX_CONFIG_BYTES + 1];
    assert_eq!(
        SbcDeviceConfig::parse(&oversize),
        Err(ConfigError::TooLarge)
    );
    for bytes in [
        &b"cvd = on\0\n"[..],
        b"# \x1b[31m\n",
        b"cvd = on\x7f\n",
        b"# \xff\n",
        "# \u{202E}\n".as_bytes(),
        "\u{FEFF}cvd = on\n".as_bytes(),
        b"cvd = on\rformat = c8\n",
    ] {
        assert!(
            matches!(
                SbcDeviceConfig::parse(bytes),
                Err(ConfigError::ForbiddenByte { .. })
            ),
            "{bytes:?}"
        );
    }
}

#[test]
fn error_text_never_echoes_file_content() {
    let Err(err) = parse("SECRET-TOKEN = hunter2\n") else {
        panic!("must reject");
    };
    let text = err.to_string();
    assert!(!text.contains("SECRET"), "{text}");
    assert!(!text.contains("hunter2"), "{text}");
    assert!(text.contains("line 1"), "{text}");
}

#[test]
fn load_reads_a_regular_file() {
    let scratch = Scratch::new("ok");
    let path = scratch.file("kiosk.conf", b"theme = shunya-dark\n");
    let Ok(cfg) = SbcDeviceConfig::load(&path) else {
        panic!("load must succeed");
    };
    assert_eq!(cfg.theme, SbcThemeId::ShunyaDark);
}

#[test]
fn load_fails_closed_on_missing_oversize_and_non_regular_paths() {
    let scratch = Scratch::new("bad");
    assert!(matches!(
        SbcDeviceConfig::load(&scratch.0.join("missing.conf")),
        Err(ConfigError::Io { .. })
    ));
    assert_eq!(
        SbcDeviceConfig::load(&scratch.0),
        Err(ConfigError::NotRegularFile)
    );
    let big = scratch.file("big.conf", &vec![b'\n'; MAX_CONFIG_BYTES + 1]);
    assert_eq!(SbcDeviceConfig::load(&big), Err(ConfigError::TooLarge));
}

#[cfg(unix)]
#[test]
fn load_rejects_symlinks_and_device_nodes() {
    let scratch = Scratch::new("link");
    let real = scratch.file("real.conf", b"cvd = on\n");
    let link = scratch.0.join("link.conf");
    if let Err(err) = std::os::unix::fs::symlink(&real, &link) {
        panic!("symlink: {err}");
    }
    assert_eq!(
        SbcDeviceConfig::load(&link),
        Err(ConfigError::NotRegularFile)
    );
    assert_eq!(
        SbcDeviceConfig::load(std::path::Path::new("/dev/zero")),
        Err(ConfigError::NotRegularFile)
    );
}

#[cfg(unix)]
#[test]
fn load_rejects_symlink_ancestor_directory() {
    let scratch = Scratch::new("anc");
    let real_dir = scratch.0.join("real");
    if let Err(err) = fs::create_dir_all(&real_dir) {
        panic!("mkdir: {err}");
    }
    let real_conf = real_dir.join("kiosk.conf");
    if let Err(err) = fs::write(&real_conf, b"cvd = on\n") {
        panic!("write: {err}");
    }
    let link_dir = scratch.0.join("link");
    if let Err(err) = std::os::unix::fs::symlink(&real_dir, &link_dir) {
        panic!("symlink dir: {err}");
    }
    assert_eq!(
        SbcDeviceConfig::load(&link_dir.join("kiosk.conf")),
        Err(ConfigError::NotRegularFile)
    );
}

#[test]
fn every_rejection_has_an_actionable_one_line_message() {
    let cases = [
        (parse("shell = x\n"), "unknown key"),
        (parse("cvd\n"), "expected 'key = value'"),
        (parse("cvd = on\ncvd = on\n"), "duplicate key 'cvd'"),
        (parse("theme = x\n"), "a theme slug"),
        (parse("cvd = x\n"), "on or off"),
        (parse("resolution = x\n"), "from 32x32 to 1920x1080"),
        (parse("format = x\n"), "auto, c8, or rgb565"),
        (parse("\0"), "printable ASCII"),
        (
            parse(&"#".repeat(MAX_CONFIG_BYTES + 1)),
            "larger than 4096 bytes",
        ),
        (
            SbcDeviceConfig::load(std::path::Path::new("/")),
            "not a regular file",
        ),
        (
            SbcDeviceConfig::load(std::path::Path::new("/nonexistent/319")),
            "cannot read config",
        ),
    ];
    for (result, needle) in cases {
        let Err(err) = result else {
            panic!("expected rejection containing {needle:?}");
        };
        let text = err.to_string();
        assert!(text.contains(needle), "{text:?} lacks {needle:?}");
        assert!(!text.contains('\n'), "{text:?}");
    }
}
