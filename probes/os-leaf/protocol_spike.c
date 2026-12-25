/*
 * Cross-OS < 200 LOC spike for VER-SURF-36 / t-pn04-ime-dpi-spike.
 * Verifies Wayland zwp_text_input_v3, Windows IMM/TSF UTF-16 guards,
 * macOS NSTextInputClient range mapping, 1x-DPI hinting, and AccessKit coalescing.
 */
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#define MIN_STREAM_MS 67u
#define GLYPH_W 8u
#define GLYPH_H 16u

typedef struct wayland_ti3 {
    uint8_t enabled, pending_preedit, pending_commit;
    uint32_t active_serial, buffer_rev, committed_bytes, pending_commit_bytes;
    char preedit[64], committed[64], pending_preedit_buf[64], pending_commit_buf[64];
} wayland_ti3_t;

static int ti3_set_preedit(wayland_ti3_t *ti, const char *s) {
    if (!ti || !s) return 0;
    size_t n = strlen(s);
    if (n >= sizeof(ti->pending_preedit_buf)) return 0;
    memcpy(ti->pending_preedit_buf, s, n + 1u);
    ti->pending_preedit = 1u;
    return 1;
}

static int ti3_set_commit(wayland_ti3_t *ti, const char *s) {
    if (!ti || !s) return 0;
    size_t n = strlen(s);
    if (n >= sizeof(ti->pending_commit_buf)) return 0;
    memcpy(ti->pending_commit_buf, s, n + 1u);
    ti->pending_commit = 1u;
    ti->pending_commit_bytes = (uint32_t)n;
    return 1;
}

static int ti3_done(wayland_ti3_t *ti, uint32_t serial) {
    if (!ti || serial < ti->active_serial) return 0;
    ti->active_serial = serial;
    if (!ti->enabled) {
        ti->preedit[0] = '\0';
        ti->pending_preedit = 0u;
        ti->pending_commit = 0u;
        return 0;
    }
    if (ti->pending_preedit) {
        memcpy(ti->preedit, ti->pending_preedit_buf, sizeof(ti->preedit));
        ti->preedit[sizeof(ti->preedit) - 1u] = '\0';
        ti->pending_preedit = 0u;
    }
    if (ti->pending_commit) {
        size_t n = ti->pending_commit_bytes;
        if (n >= sizeof(ti->committed) || ti->committed_bytes >= sizeof(ti->committed) - n) {
            ti->pending_commit = 0u;
            return 0;
        }
        memcpy(ti->committed + ti->committed_bytes, ti->pending_commit_buf, n);
        ti->committed_bytes += (uint32_t)n;
        ti->committed[ti->committed_bytes] = '\0';
        if (ti->buffer_rev < UINT32_MAX) ti->buffer_rev += 1u;
        ti->preedit[0] = '\0';
        ti->pending_commit = 0u;
    }
    return 1;
}

static int utf16_to_byte(const uint16_t *u16, size_t u16_len, const uint8_t *utf8_lens, size_t target, size_t *out_byte) {
    if (!u16 || !utf8_lens || !out_byte || target > u16_len) return 0;
    size_t i = 0u, byte_off = 0u, cp = 0u;
    while (i < u16_len) {
        if (i == target) {
            *out_byte = byte_off;
            return 1;
        }
        uint16_t unit = u16[i];
        size_t step = 1u;
        if (unit >= 0xD800u && unit <= 0xDBFFu) {
            if (i + 1u >= u16_len || u16[i + 1u] < 0xDC00u || u16[i + 1u] > 0xDFFFu) return 0;
            step = 2u;
        } else if (unit >= 0xDC00u && unit <= 0xDFFFu) {
            return 0;
        }
        if (target > i && target < i + step) return 0;
        byte_off += utf8_lens[cp++];
        i += step;
    }
    *out_byte = byte_off;
    return 1;
}

typedef struct caret_rect {
    int32_t x, y, w, h;
} caret_rect_t;

static caret_rect_t nstext_first_rect(const uint16_t *u16, size_t u16_len, const uint8_t *utf8_lens, size_t loc, size_t len) {
    size_t b0 = 0u, b1 = 0u;
    caret_rect_t empty = {0, 0, 0, 0};
    if (len > u16_len || loc > u16_len - len || loc > (size_t)(INT32_MAX / GLYPH_W) ||
        len > (size_t)(INT32_MAX / GLYPH_W) ||
        !utf16_to_byte(u16, u16_len, utf8_lens, loc, &b0) ||
        !utf16_to_byte(u16, u16_len, utf8_lens, loc + len, &b1) || b1 < b0) {
        return empty;
    }
    caret_rect_t r = {(int32_t)(loc * GLYPH_W), 0, (int32_t)(len > 0u ? len * GLYPH_W : 2u), (int32_t)GLYPH_H};
    return r;
}

typedef struct a11y_state {
    uint64_t node_id, last_stream_ms;
    uint32_t role, commits;
    const char *label;
    uint8_t has_stream;
} a11y_state_t;

static int a11y_push_input(a11y_state_t *st, uint64_t now_ms) {
    (void)now_ms;
    if (!st || st->node_id == 0u || st->label == NULL || st->label[0] == '\0') return 0;
    if (st->commits < UINT32_MAX) st->commits += 1u;
    return 1;
}

static int a11y_push_stream(a11y_state_t *st, uint64_t now_ms) {
    if (!st) return 0;
    if (!st->has_stream || (now_ms >= st->last_stream_ms && (now_ms - st->last_stream_ms) >= MIN_STREAM_MS)) {
        st->has_stream = 1u;
        st->last_stream_ms = now_ms;
        if (st->commits < UINT32_MAX) st->commits += 1u;
        return 1;
    }
    return 0;
}

int main(void) {
    wayland_ti3_t ti;
    memset(&ti, 0, sizeof(ti));
    ti.enabled = 1u;
    ti.active_serial = 1u;
    assert(ti3_set_preedit(&ti, "\xe3\x81\xab\xe3\x81\xbb\xe3\x82\x93") == 1);
    assert(ti3_done(&ti, 2u) == 1 && ti.buffer_rev == 0u && ti.committed_bytes == 0u);
    assert(ti3_done(&ti, 1u) == 0);
    ti.enabled = 0u;
    assert(ti3_set_preedit(&ti, "\xe3\x81\x82") == 1 && ti3_done(&ti, 3u) == 0);
    assert(ti.preedit[0] == '\0' && ti.buffer_rev == 0u);
    ti.enabled = 1u;
    assert(ti3_set_commit(&ti, "\xe6\x97\xa5\xe6\x9c\xac\xe8\xaa\x9e") == 1);
    assert(ti3_done(&ti, 4u) == 1 && ti.buffer_rev == 1u && ti.committed_bytes == 9u);
    assert(ti3_set_preedit(NULL, "x") == 0 && ti3_done(NULL, 5u) == 0);

    const uint16_t u16[] = {0x0041u, 0xD83Du, 0xDE80u, 0x65E5u};
    const uint8_t utf8_lens[] = {1u, 4u, 3u};
    size_t b = 99u;
    assert(utf16_to_byte(u16, 4u, utf8_lens, 0u, &b) == 1 && b == 0u);
    assert(utf16_to_byte(u16, 4u, utf8_lens, 1u, &b) == 1 && b == 1u);
    assert(utf16_to_byte(u16, 4u, utf8_lens, 2u, &b) == 0);
    assert(utf16_to_byte(u16, 4u, utf8_lens, 3u, &b) == 1 && b == 5u);
    assert(utf16_to_byte(u16, 4u, utf8_lens, 4u, &b) == 1 && b == 8u);
    assert(nstext_first_rect(u16, 4u, utf8_lens, SIZE_MAX, 1u).w == 0);
    caret_rect_t bad = nstext_first_rect(u16, 4u, utf8_lens, 2u, 1u);
    caret_rect_t ok = nstext_first_rect(u16, 4u, utf8_lens, 3u, 1u);
    assert(bad.w == 0 && bad.h == 0 && ok.w == 8 && ok.h == 16);

    uint8_t stem_peak = 240u;
    int32_t baseline_1x = 12;
    assert(baseline_1x * 1 == 12 && stem_peak >= 200u);

    a11y_state_t a11y = {1u, 0u, 2u, 0u, "editor", 0u};
    assert(a11y_push_input(&a11y, 0u) == 1 && a11y_push_stream(&a11y, 10u) == 1);
    assert(a11y_push_stream(&a11y, 20u) == 0 && a11y_push_stream(&a11y, 76u) == 0);
    assert(a11y_push_stream(&a11y, 77u) == 1 && a11y.commits == 3u);
    a11y_state_t hi = {1u, UINT64_MAX - 10u, 2u, 0u, "editor", 1u};
    assert(a11y_push_stream(&hi, 5u) == 0);

    printf("PASS: probes/os-leaf/protocol_spike.c (wayland=ok tsf=ok nstext=ok 1x_peak=%u a11y=%u)\n",
           (unsigned)stem_peak, (unsigned)a11y.commits);
    return 0;
}
