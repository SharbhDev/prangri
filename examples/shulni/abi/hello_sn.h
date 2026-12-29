#ifndef SRX_ABI_HELLO_SN_H
#define SRX_ABI_HELLO_SN_H

#include <stddef.h>
#include <stdint.h>

#define SRX_ABI_VERSION 1u

#ifndef SRX_STATIC_ASSERT
#if defined(__cplusplus) || (defined(__STDC_VERSION__) && __STDC_VERSION__ >= 202311L)
#define SRX_STATIC_ASSERT(cond, msg) static_assert(cond, msg)
#else
#define SRX_STATIC_ASSERT(cond, msg) _Static_assert(cond, msg)
#endif
#endif

#ifndef SRX_ZERO_INIT
#if defined(__cplusplus) || (defined(__STDC_VERSION__) && __STDC_VERSION__ >= 202311L)
#define SRX_ZERO_INIT {}
#else
#define SRX_ZERO_INIT {0}
#endif
#endif

#ifndef SRX_SLICE_LIT
#ifdef __cplusplus
#define SRX_SLICE_LIT(len_u) srx_slice_t{0u, 0u, (len_u), 0u}
#else
#define SRX_SLICE_LIT(len_u) (srx_slice_t){0u, 0u, (len_u), 0u}
#endif
#endif

#ifdef __cplusplus
extern "C" {
#endif

#ifndef SRX_SLICE_T_DEFINED
#define SRX_SLICE_T_DEFINED
typedef struct srx_slice {
    uint32_t arena_id;
    uint32_t offset;
    uint32_t len;
    uint32_t reserved;
} srx_slice_t;
SRX_STATIC_ASSERT(sizeof(srx_slice_t) == 16u, "srx_slice_t size");
SRX_STATIC_ASSERT(offsetof(srx_slice_t, offset) == 4u, "srx_slice_t offset");
#endif

typedef struct srx_counter__CounterCard {
    int32_t value;
    int32_t min_val;
    int32_t max_val;
    uint32_t steps;
    uint8_t clamped;
} srx_counter__CounterCard_t;
SRX_STATIC_ASSERT(sizeof(srx_counter__CounterCard_t) == 20u, "srx_counter__CounterCard_t size");
SRX_STATIC_ASSERT(offsetof(srx_counter__CounterCard_t, value) == 0u, "srx_counter__CounterCard_t.value");
SRX_STATIC_ASSERT(offsetof(srx_counter__CounterCard_t, min_val) == 4u, "srx_counter__CounterCard_t.min_val");
SRX_STATIC_ASSERT(offsetof(srx_counter__CounterCard_t, max_val) == 8u, "srx_counter__CounterCard_t.max_val");
SRX_STATIC_ASSERT(offsetof(srx_counter__CounterCard_t, steps) == 12u, "srx_counter__CounterCard_t.steps");
SRX_STATIC_ASSERT(offsetof(srx_counter__CounterCard_t, clamped) == 16u, "srx_counter__CounterCard_t.clamped");

srx_counter__CounterCard_t sn_counter__counter_new(int32_t sn_v_initial, int32_t sn_v_min_val, int32_t sn_v_max_val);
int32_t sn_counter__counter_step(srx_counter__CounterCard_t * sn_v_c, int32_t sn_v_delta);
int32_t sn_counter__counter_reset(srx_counter__CounterCard_t * sn_v_c, int32_t sn_v_value);
uint8_t sn_counter__counter_in_bounds(const srx_counter__CounterCard_t * sn_v_c);
uint32_t sn_hello_sn_verify(void);

#ifdef __cplusplus
}
#endif

#endif /* SRX_ABI_HELLO_SN_H */
