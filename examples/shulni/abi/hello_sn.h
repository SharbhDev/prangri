#ifndef SRX_ABI_HELLO_SN_H
#define SRX_ABI_HELLO_SN_H

#include <stddef.h>
#include <stdint.h>

#define SRX_ABI_VERSION 1u

typedef struct srx_slice {
    uint32_t arena_id;
    uint32_t offset;
    uint32_t len;
    uint32_t reserved;
} srx_slice_t;
_Static_assert(sizeof(srx_slice_t) == 16u, "srx_slice_t size");
_Static_assert(offsetof(srx_slice_t, offset) == 4u, "srx_slice_t offset");

typedef struct srx_counter__CounterCard {
    int32_t value;
    int32_t min_val;
    int32_t max_val;
    uint32_t steps;
    uint8_t clamped;
} srx_counter__CounterCard_t;
_Static_assert(sizeof(srx_counter__CounterCard_t) == 20u, "srx_counter__CounterCard_t size");
_Static_assert(offsetof(srx_counter__CounterCard_t, value) == 0u, "srx_counter__CounterCard_t.value");
_Static_assert(offsetof(srx_counter__CounterCard_t, min_val) == 4u, "srx_counter__CounterCard_t.min_val");
_Static_assert(offsetof(srx_counter__CounterCard_t, max_val) == 8u, "srx_counter__CounterCard_t.max_val");
_Static_assert(offsetof(srx_counter__CounterCard_t, steps) == 12u, "srx_counter__CounterCard_t.steps");
_Static_assert(offsetof(srx_counter__CounterCard_t, clamped) == 16u, "srx_counter__CounterCard_t.clamped");

srx_counter__CounterCard_t sn_counter__counter_new(int32_t sn_v_initial, int32_t sn_v_min_val, int32_t sn_v_max_val);
int32_t sn_counter__counter_step(srx_counter__CounterCard_t * sn_v_c, int32_t sn_v_delta);
int32_t sn_counter__counter_reset(srx_counter__CounterCard_t * sn_v_c, int32_t sn_v_value);
uint8_t sn_counter__counter_in_bounds(const srx_counter__CounterCard_t * sn_v_c);
uint32_t sn_hello_sn_verify(void);

#endif /* SRX_ABI_HELLO_SN_H */
