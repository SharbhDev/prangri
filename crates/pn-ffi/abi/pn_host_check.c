/* SPDX-License-Identifier: Apache-2.0 */
/* Standalone C11/C23 compile-and-layout check for crates/pn-ffi/abi/pn_host.h. */

#include "pn_host.h"

#include <stdio.h>

int main(void) {
    if (PN_HOST_ABI_VERSION != 1u) {
        return 1;
    }
    if (sizeof(pn_SurfaceDescriptorV1_t) != 32u) {
        return 2;
    }
    if (sizeof(pn_FfiFaultEntry_t) != 32u) {
        return 3;
    }
    if (sizeof(pn_FfiFaultEntry_t) * PN_MAX_FFI_FAULT_SLOTS != 2048u) {
        return 4;
    }
    if (sizeof(pn_OsLeafVtableV1_t) != 8u + 7u * sizeof(void*)) {
        return 5;
    }
    puts("pn_host.h layout check passed");
    return 0;
}
