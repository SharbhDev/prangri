/* SPDX-License-Identifier: Apache-2.0 */
/* Standalone C++23 direct-include and layout check for crates/pn-ffi/abi/pn_host.h. */

#include <cstdio>

#include "pn_host.h"

static_assert(PN_HOST_ABI_VERSION == 1u, "PN_HOST_ABI_VERSION");
static_assert(sizeof(pn_SurfaceDescriptorV1_t) == 32u, "pn_SurfaceDescriptorV1_t size");
static_assert(sizeof(pn_FfiFaultEntry_t) == 32u, "pn_FfiFaultEntry_t size");
static_assert(
    sizeof(pn_FfiFaultEntry_t) * PN_MAX_FFI_FAULT_SLOTS == 2048u,
    "fault ring size"
);
static_assert(
    sizeof(pn_OsLeafVtableV1_t) == 8u + 7u * sizeof(void*),
    "pn_OsLeafVtableV1_t size"
);

int main() {
    std::puts("pn_host.h C++23 layout check passed");
    return 0;
}
