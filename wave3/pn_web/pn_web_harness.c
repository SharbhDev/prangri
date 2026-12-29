#include <stdio.h>
#include "pn_web.h"

static srx_arr_u8_256_t make_html_256(const char *s, uint32_t *out_len) {
    srx_arr_u8_256_t buf = {{0}};
    uint32_t n = 0u;
    while (s[n] != '\0' && n < 256u) {
        buf.data[n] = (uint8_t)s[n];
        n++;
    }
    *out_len = n;
    return buf;
}

int main(void) {
    if (sn_web_camera_verify() != 1u) {
        fprintf(stderr, "web_camera_verify failed\n");
        return 1;
    }
    if (sn_web_dom_verify() != 1u) {
        fprintf(stderr, "web_dom_verify failed\n");
        return 1;
    }
    if (sn_web_security_verify() != 1u) {
        fprintf(stderr, "web_security_verify failed\n");
        return 1;
    }

    srx_camera__CameraGuard32_t g = sn_camera__camera_new();
    if (sn_camera__camera_request_track(&g, 7u, 1u, 1u) != 0u ||
        sn_camera__camera_active_count(&g) != 1u ||
        sn_camera__camera_stop_all(&g) != 1u ||
        sn_camera__camera_stopped_total(&g) != 1u) {
        fprintf(stderr, "camera direct check failed\n");
        return 1;
    }
    g.stopped_tracks = UINT64_MAX - 1u;
    if (sn_camera__camera_request_track(&g, 8u, 1u, 1u) != 0u ||
        sn_camera__camera_request_track(&g, 9u, 1u, 1u) != 0u ||
        sn_camera__camera_stop_all(&g) != 2u ||
        sn_camera__camera_stopped_total(&g) != UINT64_MAX) {
        fprintf(stderr, "camera saturation check failed\n");
        return 1;
    }

    srx_dom__DomBridge256_t d = sn_dom__dom_new();
    if (sn_dom__dom_sync_selection(&d, 4, 8, 16u, 9u, 3u) != 6u ||
        d.sel_u16_start != 3u || d.sel_u16_end != 9u ||
        sn_dom__dom_announce_live(&d, 4u) != 1u) {
        fprintf(stderr, "dom direct check failed\n");
        return 1;
    }
    d.aria_seq = UINT64_MAX;
    if (sn_dom__dom_announce_live(&d, 4u) != UINT64_MAX) {
        fprintf(stderr, "dom aria_seq saturation check failed\n");
        return 1;
    }

    /* Pairing slug validator must reject leading dash while accepting interior dash. */
    srx_arr_u8_64_t bad_slug = {{'-', 's', 'l', 'u', 'g', 0u}};
    srx_arr_u8_64_t ok_slug = {{'a', '-', 's', 'l', 'u', 'g', 0u}};
    if (sn_security__security_validate_pairing(10u, 0u, 0u, bad_slug, 5u) != 2u ||
        sn_security__security_validate_pairing(10u, 0u, 0u, ok_slug, 6u) != 0u) {
        fprintf(stderr, "security_validate_pairing leading-dash check failed\n");
        return 1;
    }
    const char *reserved_slugs[] = {"CON", "PRN", "AUX", "nul", "COM1", "com9", "LPT1", "lpt9"};
    for (uint32_t i = 0u; i < 8u; ++i) {
        srx_arr_u8_64_t rs = {{0}};
        uint32_t n = 0u;
        while (reserved_slugs[i][n] != '\0') {
            rs.data[n] = (uint8_t)reserved_slugs[i][n];
            n++;
        }
        if (sn_security__security_validate_pairing(10u, 0u, 0u, rs, n) != 2u) {
            fprintf(stderr, "security_validate_pairing accepted reserved slug: %s\n", reserved_slugs[i]);
            return 1;
        }
    }
    const char *safe_slugs[] = {"COM0", "LPT0", "con1", "pair_01-ok"};
    for (uint32_t i = 0u; i < 4u; ++i) {
        srx_arr_u8_64_t ss = {{0}};
        uint32_t n = 0u;
        while (safe_slugs[i][n] != '\0') {
            ss.data[n] = (uint8_t)safe_slugs[i][n];
            n++;
        }
        if (sn_security__security_validate_pairing(10u, 0u, 0u, ss, n) != 0u) {
            fprintf(stderr, "security_validate_pairing rejected safe slug: %s\n", safe_slugs[i]);
            return 1;
        }
    }

    /* Relay URL validator must reject CSP delimiters, quotes, angle brackets, fragment/userinfo, and non-ASCII bytes. */
    const uint8_t bad_bytes[] = {',', '"', '\'', '<', '>', '\\', '#', '@', 0x80u, 0xE2u};
    for (uint32_t i = 0u; i < 10u; ++i) {
        srx_arr_u8_128_t u = {{0}};
        u.data[0] = 'h';
        u.data[1] = bad_bytes[i];
        if (sn_security__security_validate_relay(u, 2u, 0u, 1u) != 3u) {
            fprintf(stderr, "security_validate_relay accepted unsafe byte 0x%02x\n", bad_bytes[i]);
            return 1;
        }
    }
    const char *bad_pct[] = {"h%0a", "h%0D", "h%00", "h%2f", "h%5c", "h%", "h%2", "h%ZZ"};
    for (uint32_t i = 0u; i < 8u; ++i) {
        srx_arr_u8_128_t u = {{0}};
        uint32_t n = 0u;
        while (bad_pct[i][n] != '\0') {
            u.data[n] = (uint8_t)bad_pct[i][n];
            n++;
        }
        if (sn_security__security_validate_relay(u, n, 0u, 1u) != 3u) {
            fprintf(stderr, "security_validate_relay accepted unsafe pct: %s\n", bad_pct[i]);
            return 1;
        }
    }
    srx_arr_u8_128_t ok_pct = {{'h', '%', '2', '0', 0u}};
    if (sn_security__security_validate_relay(ok_pct, 4u, 0u, 1u) != 0u) {
        fprintf(stderr, "security_validate_relay rejected safe %%20\n");
        return 1;
    }

    /* Strict CSP inline-style and HTML comment-quote bypass guard. */
    uint32_t hlen = 0u;
    const char *safe_html[] = {
        "<!-- don't --><div class=\"pn-sr-only\">ok</div>",
        "<div title=\"style=1\">ok</div>",
        "<div data-style=\"x\">ok</div>",
        "<!DOCTYPE html><div class=\"pn-sr-only\" title=\"a>b\">ok</div>",
        "<!--><div class=\"pn-sr-only\">ok</div>",
        "<!---><div class=\"pn-sr-only\">ok</div>",
        "<!-- ok --!><div class=\"pn-sr-only\">ok</div>"
    };
    for (uint32_t i = 0u; i < 7u; ++i) {
        srx_arr_u8_256_t h = make_html_256(safe_html[i], &hlen);
        if (sn_security__security_validate_no_inline_style(h, hlen) == 0u) {
            fprintf(stderr, "security_validate_no_inline_style rejected safe html: %s\n", safe_html[i]);
            return 1;
        }
    }
    const char *unsafe_html[] = {
        "<!-- don't --><div style=\"color:red\">x</div>",
        "<!-- unterminated",
        "<div class=\"unclosed",
        "<div class=\"ok\"",
        "<svg:style>x</svg:style>",
        "<?xml-stylesheet href=\"a.css\"?>",
        "<div/style = \"x\">",
        "<!--><style>body{display:none}</style>-->",
        "<!---><div style=\"color:red\">x</div>-->",
        "<!-- ok --!><style>body{display:none}</style>-->",
        "<!a '><style>body{display:none}</style><a '>",
        "<![CDATA[<style>body{display:none}</style>]]>",
        "<div title=foo\" style=\"color:red\" data-x=y\">x</div>",
        "<div title=foo' style='color:red' data-x=y'>x</div>",
        "<div title=\"a>b\" style=\"color:red\">x</div>"
    };
    for (uint32_t i = 0u; i < 15u; ++i) {
        srx_arr_u8_256_t h = make_html_256(unsafe_html[i], &hlen);
        if (sn_security__security_validate_no_inline_style(h, hlen) != 0u) {
            fprintf(stderr, "security_validate_no_inline_style accepted unsafe html: %s\n", unsafe_html[i]);
            return 1;
        }
    }
    srx_arr_u8_256_t nul_h = {{'<', 'd', 'i', 'v', 0u, '>', 0u}};
    if (sn_security__security_validate_no_inline_style(nul_h, 6u) != 0u ||
        sn_security__security_validate_no_inline_style(nul_h, 257u) != 0u) {
        fprintf(stderr, "security_validate_no_inline_style NUL/len guard failed\n");
        return 1;
    }

    printf("OK wave3/pn_web C23 UBSan parity passed\n");
    return 0;
}
