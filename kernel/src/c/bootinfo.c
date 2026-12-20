/* SPDX-License-Identifier: Apache-2.0 */
/* SPDX-FileCopyrightText: 2026 윤병익 (BYUNG-IK YEUN) and Y4 contributors */
/* SPDX-FileCopyrightText: 2026 Leo Lee */
#include <stdint.h>
#include <stdbool.h>
#include <stddef.h>
#include <sel4/config.h>

/* This single-threaded root task uses inline libsel4 stubs without a TLS runtime. */
#undef CONFIG_LIB_SEL4_USE_THREAD_LOCALS
#include <sel4/sel4.h>

seL4_IPCBuffer *__sel4_ipc_buffer;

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

/*
 * Count normal RAM regions large enough for a 4 KiB frame at boot.
 * The caller supplies distinct outputs. Read first_slot only if count > 0.
 */
bool y4_count_ram_regions(
    uintptr_t boot_info,
    uintptr_t *region_count,
    uintptr_t *first_slot)
{
    const seL4_BootInfo *bi = (const seL4_BootInfo *)boot_info;

    if (bi == NULL || region_count == NULL || first_slot == NULL ||
        bi->untyped.end < bi->untyped.start) {
        return false;
    }

    const size_t length = bi->untyped.end - bi->untyped.start;
    const size_t capacity = sizeof(bi->untypedList) / sizeof(bi->untypedList[0]);
    if (length > capacity) {
        return false;
    }

    size_t count = 0;
    for (size_t i = 0; i < length; i++) {
        const seL4_UntypedDesc *desc = &bi->untypedList[i];
        if (desc->isDevice == 0 && desc->sizeBits >= 12) {
            if (count == 0) {
                *first_slot = bi->untyped.start + i;
            }
            count++;
        }
    }

    *region_count = count;
    return true;
}

/* Called once at boot, before any initial empty slot has been used. */
uintptr_t y4_retype_frame(
    uintptr_t boot_info,
    uintptr_t untyped_slot,
    uintptr_t frame_slot)
{
    const seL4_BootInfo *bi = (const seL4_BootInfo *)boot_info;
    if (bi == NULL || bi->ipcBuffer == NULL ||
        untyped_slot < bi->untyped.start || untyped_slot >= bi->untyped.end ||
        frame_slot < bi->empty.start || frame_slot >= bi->empty.end) {
        return seL4_InvalidArgument;
    }

    seL4_SetIPCBuffer(bi->ipcBuffer);
    return seL4_Untyped_Retype(
        untyped_slot,
        seL4_X86_4K, 0,             /* Fixed-size frame. */
        seL4_CapInitThreadCNode,
        0, 0,                       /* Use the root CNode directly. */
        frame_slot, 1);             /* Install one frame capability. */
}
