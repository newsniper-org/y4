/* SPDX-License-Identifier: Apache-2.0 */
/* SPDX-FileCopyrightText: 2026 윤병익 (BYUNG-IK YEUN) and Y4 contributors */
/* SPDX-FileCopyrightText: 2026 Leo Lee */
#include <stdint.h>
#include <stdbool.h>
#include <stddef.h>
#include <sel4/bootinfo.h>

/*
 * Read the half-open range of empty slots in the initial CNode.
 * The caller owns the BootInfo frame and three distinct output words.
 * Leave all outputs unchanged if validation fails.
 */
bool y4_get_empty_slots(
    uintptr_t boot_info,
    uintptr_t *start,
    uintptr_t *end,
    uintptr_t *count)
{
    const seL4_BootInfo *bi = (const seL4_BootInfo *)boot_info;

    if (bi == NULL || start == NULL || end == NULL || count == NULL ||
        bi->empty.end < bi->empty.start) {
        return false;
    }

    *start = bi->empty.start;
    *end = bi->empty.end;
    *count = bi->empty.end - bi->empty.start;

    return true;
}
