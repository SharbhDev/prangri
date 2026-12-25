#include <stdio.h>
#include "hello_sn.h"

int main(void) {
    if (sn_hello_sn_verify() != 1u) {
        fprintf(stderr, "hello_sn_verify failed\n");
        return 1;
    }

    srx_counter__CounterCard_t c = sn_counter__counter_new(2, -5, 5);
    if (sn_counter__counter_in_bounds(&c) != 1u) {
        fprintf(stderr, "counter_in_bounds failed\n");
        return 1;
    }
    if (sn_counter__counter_step(&c, 10) != 5 || c.clamped != 1u || c.steps != 1u) {
        fprintf(stderr, "counter_step high clamp failed\n");
        return 1;
    }
    if (sn_counter__counter_reset(&c, -20) != -5 || c.clamped != 1u || c.steps != 0u) {
        fprintf(stderr, "counter_reset low clamp failed\n");
        return 1;
    }

    srx_counter__CounterCard_t hi = sn_counter__counter_new(2147483640, -2147483647, 2147483647);
    if (sn_counter__counter_step(&hi, 100) != 2147483647 || hi.clamped != 1u) {
        fprintf(stderr, "counter_step i32 overflow clamp failed\n");
        return 1;
    }
    hi.steps = 4294967295u;
    (void)sn_counter__counter_step(&hi, 0);
    if (hi.steps != 4294967295u) {
        fprintf(stderr, "counter_step steps saturation failed\n");
        return 1;
    }

    printf("OK examples/shulni C11 UBSan parity passed\n");
    return 0;
}
