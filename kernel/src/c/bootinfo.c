/* SPDX-License-Identifier: Apache-2.0 */
/* SPDX-FileCopyrightText: 2026 윤병익 (BYUNG-IK YEUN) and Y4 contributors */
/* SPDX-FileCopyrightText: 2026 Leo Lee */
#include <stdint.h>
#include <stdbool.h>
#include <stddef.h>
#include <sel4/config.h>
#include <sel4/sel4.h>

#if !defined(CONFIG_LIB_SEL4_USE_THREAD_LOCALS) || !defined(CONFIG_SET_TLS_BASE_SELF)
#error "The x86-64 boot task requires libsel4 TLS and seL4_SetTLSBase"
#endif

LIBSEL4_THREAD_LOCAL seL4_IPCBuffer *__sel4_ipc_buffer;

/*
 * x86-64 local-exec TLS: the thread pointer at FS:0 points to itself.
 * The linker checks that the only TLS data is the pointer at FS:-8.
 * Only the winner of _start may install this initial thread's block.
 */
static struct {
    seL4_IPCBuffer *ipc;
    void *self;
} boot_tls;

/* Only the boot thread owns the initial free-slot and VSpace snapshot.
 * Every thread calling libsel4 must already have its own valid TLS block. */
static bool owns_boot_resources(void)
{
    return __builtin_thread_pointer() == &boot_tls.self && seL4_GetIPCBuffer() != NULL;
}

bool y4_init_boot_ipc(uintptr_t boot_info)
{
    if (boot_info == 0 || boot_info % seL4_BootInfoFrameSize != 0 ||
        boot_info > seL4_UserTop - seL4_BootInfoFrameSize) {
        return false;
    }
    const seL4_BootInfo *bi = (const seL4_BootInfo *)boot_info;
    if (bi->ipcBuffer == NULL || (uintptr_t)bi->ipcBuffer % _Alignof(seL4_IPCBuffer) != 0) {
        return false;
    }

    boot_tls.self = &boot_tls.self;
    seL4_SetTLSBase((seL4_Word)&boot_tls.self);
    /* The inline syscall has no memory clobber. Keep TLS accesses after it. */
    __asm__ volatile ("" ::: "memory");
    seL4_SetIPCBuffer(bi->ipcBuffer);
    __asm__ volatile ("" ::: "memory");
    return owns_boot_resources() && boot_tls.ipc == bi->ipcBuffer;
}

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
    if (!owns_boot_resources() || bi == NULL || bi->ipcBuffer != seL4_GetIPCBuffer() ||
        untyped_slot < bi->untyped.start || untyped_slot >= bi->untyped.end ||
        frame_slot < bi->empty.start || frame_slot >= bi->empty.end) {
        return seL4_InvalidArgument;
    }

    return seL4_Untyped_Retype(
        untyped_slot,
        seL4_X86_4K, 0,             /* Fixed-size frame. */
        seL4_CapInitThreadCNode,
        0, 0,                       /* Use the root CNode directly. */
        frame_slot, 1);             /* Install one frame capability. */
}

/*
 * At x86-64 boot, seL4 maps the image, IPC buffer, BootInfo and extra
 * BootInfo pages consecutively. Count mapped pages, not payload bytes:
 * the kernel may round the extra allocation up to a power of two.
 * Only valid before the root task makes any other mappings.
 */
uintptr_t y4_map_frame(uintptr_t boot_info, uintptr_t frame_slot, uintptr_t *vaddr)
{
    const seL4_BootInfo *bi = (const seL4_BootInfo *)boot_info;
    const uintptr_t page_size = (uintptr_t)1 << seL4_PageBits;
    if (!owns_boot_resources() || bi == NULL || vaddr == NULL || boot_info % page_size != 0 ||
        boot_info >= seL4_UserTop || bi->extraBIPages.end < bi->extraBIPages.start) {
        return seL4_InvalidArgument;
    }

    const uintptr_t extra_pages = bi->extraBIPages.end - bi->extraBIPages.start;
    const uintptr_t remaining = (seL4_UserTop - boot_info) / page_size;
    /* Allow one page each for BootInfo itself and the new frame. */
    if (remaining < 2 || extra_pages > remaining - 2) {
        return seL4_InvalidArgument;
    }

    const uintptr_t addr = boot_info + seL4_BootInfoFrameSize + extra_pages * page_size;
    seL4_Error error = seL4_X86_Page_Map(frame_slot, seL4_CapInitThreadVSpace,
                                        addr, seL4_ReadWrite, seL4_X86_Default_VMAttributes);
    if (error == seL4_NoError) {
        *vaddr = addr;
    }
    return error;
}

uintptr_t y4_unmap_frame(uintptr_t frame_slot)
{
    if (!owns_boot_resources()) {
        return seL4_InvalidArgument;
    }
    return seL4_X86_Page_Unmap(frame_slot);
}

uintptr_t y4_delete_frame(uintptr_t frame_slot)
{
    if (!owns_boot_resources()) {
        return seL4_InvalidArgument;
    }
    return seL4_CNode_Delete(seL4_CapInitThreadCNode, frame_slot, seL4_WordBits);
}
