#include <cstdint>
#include <cstdio>

#include "pn_web.h"

static_assert(sizeof(srx_camera__CameraGuard32_t) == 280u, "CameraGuard32 ABI size");
static_assert(sizeof(srx_dom__DomBridge256_t) == 296u, "DomBridge256 ABI size");
static_assert(sizeof(srx_dom__FindStats_t) == 16u, "FindStats ABI size");

int main() {
    if (sn_web_camera_verify() != 1u ||
        sn_web_dom_verify() != 1u ||
        sn_web_security_verify() != 1u) {
        std::fprintf(stderr, "C++23 pn_web verify entry failed\n");
        return 1;
    }
    const uint8_t bad_relay[2] = {'#', '@'};
    for (uint8_t b : bad_relay) {
        srx_arr_u8_128_t u = {{0}};
        u.data[0] = 'h';
        u.data[1] = b;
        if (sn_security__security_validate_relay(u, 2u, 0u, 1u) != 3u) {
            std::fprintf(stderr, "C++23 security_validate_relay accepted 0x%02x\n", b);
            return 1;
        }
    }
    const char *bad_cmt = "<!-- don't --><div style=\"color:red\">x</div>";
    const char *ok_cmt = "<!-- don't --><div class=\"pn-sr-only\">ok</div>";
    srx_arr_u8_256_t hb = {{0}};
    srx_arr_u8_256_t ho = {{0}};
    uint32_t nb = 0u;
    uint32_t no = 0u;
    while (bad_cmt[nb] != '\0') {
        hb.data[nb] = static_cast<uint8_t>(bad_cmt[nb]);
        nb++;
    }
    while (ok_cmt[no] != '\0') {
        ho.data[no] = static_cast<uint8_t>(ok_cmt[no]);
        no++;
    }
    if (sn_security__security_validate_no_inline_style(hb, nb) != 0u ||
        sn_security__security_validate_no_inline_style(ho, no) == 0u) {
        std::fprintf(stderr, "C++23 security_validate_no_inline_style mismatch\n");
        return 1;
    }
    const char *bad_pct[] = {"h%0a", "h%0d", "h%2f", "h%5c", "h%", "h%2", "h%ZZ"};
    for (const char *s : bad_pct) {
        srx_arr_u8_128_t u = {{0}};
        uint32_t n = 0u;
        while (s[n] != '\0') {
            u.data[n] = static_cast<uint8_t>(s[n]);
            n++;
        }
        if (sn_security__security_validate_relay(u, n, 0u, 1u) != 3u) {
            std::fprintf(stderr, "C++23 security_validate_relay accepted %s\n", s);
            return 1;
        }
    }
    srx_arr_u8_128_t ok_pct = {{'h', '%', '2', '0', 0u}};
    if (sn_security__security_validate_relay(ok_pct, 4u, 0u, 1u) != 0u) {
        std::fprintf(stderr, "C++23 security_validate_relay rejected %%20\n");
        return 1;
    }
    const char *html5_bad[] = {
        "<!--><style>body{display:none}</style>-->",
        "<!---><div style=\"color:red\">x</div>-->",
        "<!-- ok --!><style>body{display:none}</style>-->",
        "<!a '><style>body{display:none}</style><a '>",
        "<![CDATA[<style>body{display:none}</style>]]>",
        "<div title=foo\" style=\"color:red\" data-x=y\">x</div>"
    };
    for (const char *s : html5_bad) {
        srx_arr_u8_256_t h = {{0}};
        uint32_t n = 0u;
        while (s[n] != '\0') {
            h.data[n] = static_cast<uint8_t>(s[n]);
            n++;
        }
        if (sn_security__security_validate_no_inline_style(h, n) != 0u) {
            std::fprintf(stderr, "C++23 security_validate_no_inline_style accepted %s\n", s);
            return 1;
        }
    }
    const char *doctype_ok = "<!DOCTYPE html><div class=\"pn-sr-only\" title=\"a>b\">ok</div>";
    srx_arr_u8_256_t hd = {{0}};
    uint32_t nd = 0u;
    while (doctype_ok[nd] != '\0') {
        hd.data[nd] = static_cast<uint8_t>(doctype_ok[nd]);
        nd++;
    }
    if (sn_security__security_validate_no_inline_style(hd, nd) == 0u) {
        std::fprintf(stderr, "C++23 security_validate_no_inline_style rejected doctype\n");
        return 1;
    }
    srx_arr_u8_64_t bad_slug = {{'-', 's', 'l', 'u', 'g', 0u}};
    if (sn_security__security_validate_pairing(10u, 0u, 0u, bad_slug, 5u) != 2u) {
        std::fprintf(stderr, "C++23 security_validate_pairing accepted leading dash\n");
        return 1;
    }
    const char *reserved_slugs[] = {"CON", "PRN", "AUX", "nul", "COM1", "com9", "LPT1", "lpt9"};
    for (const char *s : reserved_slugs) {
        srx_arr_u8_64_t rs = {{0}};
        uint32_t n = 0u;
        while (s[n] != '\0') {
            rs.data[n] = static_cast<uint8_t>(s[n]);
            n++;
        }
        if (sn_security__security_validate_pairing(10u, 0u, 0u, rs, n) != 2u) {
            std::fprintf(stderr, "C++23 security_validate_pairing accepted reserved slug: %s\n", s);
            return 1;
        }
    }
    const char *safe_slugs[] = {"COM0", "LPT0", "con1", "pair_01-ok"};
    for (const char *s : safe_slugs) {
        srx_arr_u8_64_t ss = {{0}};
        uint32_t n = 0u;
        while (s[n] != '\0') {
            ss.data[n] = static_cast<uint8_t>(s[n]);
            n++;
        }
        if (sn_security__security_validate_pairing(10u, 0u, 0u, ss, n) != 0u) {
            std::fprintf(stderr, "C++23 security_validate_pairing rejected safe slug: %s\n", s);
            return 1;
        }
    }
    srx_camera__CameraGuard32_t g = sn_camera__camera_new();
    g.stopped_tracks = UINT64_MAX - 1u;
    if (sn_camera__camera_request_track(&g, 1u, 1u, 1u) != 0u ||
        sn_camera__camera_request_track(&g, 2u, 1u, 1u) != 0u ||
        sn_camera__camera_stop_all(&g) != 2u ||
        sn_camera__camera_stopped_total(&g) != UINT64_MAX) {
        std::fprintf(stderr, "C++23 camera_stop_all saturation failed\n");
        return 1;
    }
    srx_dom__DomBridge256_t d = sn_dom__dom_new();
    d.aria_seq = UINT64_MAX;
    if (sn_dom__dom_announce_live(&d, 4u) != UINT64_MAX) {
        std::fprintf(stderr, "C++23 dom_announce_live saturation failed\n");
        return 1;
    }
    std::printf("OK wave3/pn_web C++23 UBSan interop passed\n");
    return 0;
}
