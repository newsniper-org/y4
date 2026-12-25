/* SPDX-License-Identifier: Apache-2.0 */
/* SPDX-FileCopyrightText: 2026 Y4 contributors */

#include <pthread.h>
#include <sel4/sel4.h>

/* No seL4 syscall may run on the host, even if the owner check regresses. */
static seL4_Error unexpected_call(seL4_CPtr cap, ...)
{
    (void)cap;
    __builtin_trap();
}

#define seL4_Untyped_Retype unexpected_call
#define seL4_X86_Page_Map unexpected_call
#define seL4_X86_Page_Unmap unexpected_call
#define seL4_CNode_Delete unexpected_call
#define seL4_SetTLSBase unexpected_call
#include "../src/c/bootinfo.c"

enum { THREADS = 32 };
static pthread_barrier_t barrier;
static seL4_IPCBuffer buffers[THREADS];

static void *worker(void *arg)
{
    if (seL4_GetIPCBuffer() != NULL) {
        __builtin_trap();
    }
    seL4_SetIPCBuffer(arg);
    pthread_barrier_wait(&barrier);
    if (seL4_GetIPCBuffer() != arg || owns_boot_resources()) {
        __builtin_trap();
    }

    /* Each worker has a valid private IPC buffer but no boot ownership. */
    _Alignas(4096) seL4_BootInfo bi = { .ipcBuffer = arg };
    bi.untyped.end = 1;
    bi.empty.start = 1;
    bi.empty.end = 2;
    uintptr_t addr = 123;
    if (y4_retype_frame((uintptr_t)&bi, 0, 1) != seL4_InvalidArgument ||
        y4_map_frame((uintptr_t)&bi, 1, &addr) != seL4_InvalidArgument || addr != 123 ||
        y4_unmap_frame(1) != seL4_InvalidArgument ||
        y4_delete_frame(1) != seL4_InvalidArgument) {
        __builtin_trap();
    }
    pthread_barrier_wait(&barrier);
    return seL4_GetIPCBuffer();
}

int main(void)
{
    pthread_t threads[THREADS];
    if (pthread_barrier_init(&barrier, NULL, THREADS) != 0) {
        return 1;
    }
    for (size_t i = 0; i < THREADS; i++) {
        if (pthread_create(&threads[i], NULL, worker, &buffers[i]) != 0) {
            return 2;
        }
    }
    for (size_t i = 0; i < THREADS; i++) {
        void *observed;
        if (pthread_join(threads[i], &observed) != 0 || observed != &buffers[i]) {
            return 3;
        }
    }
    pthread_barrier_destroy(&barrier);
    return seL4_GetIPCBuffer() != NULL;
}
