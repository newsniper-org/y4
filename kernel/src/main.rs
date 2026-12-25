// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 윤병익 (BYUNG-IK YEUN) and Y4 contributors

//! Y4 root task — Phase B step 5 milestone: `Hello, Y4` on the serial
//! console.
//!
//! Layout:
//!
//! - **`_start`** — claims the initial stack once and calls [`rust_main`].
//! - **[`rust_main`]** — prints the boot information and probes one temporary frame,
//!   then enters an idle loop (root task must not return; doing so
//!   delivers a fault to seL4 which would panic the kernel).
//! - **[`debug_put_char`]** — invokes the seL4 `SysDebugPutChar = -9`
//!   syscall via inline asm.  Available because the kernel was built
//!   with `KernelDebugBuild = ON` and `KernelPrinting = ON`
//!   (`boot/x86_64-debug.cmake`).
//!
//! This is the *first* userland the seL4 base hands control to.  All
//! subsequent Y4 specialization (lease scheduler, capsule init, scheme
//! registry bootstrap) layers on top of this entry point in dependent
//! PRs.

#![no_std]
#![no_main]
#![allow(clippy::missing_safety_doc)]

mod entry;

use core::arch::asm;
use core::panic::PanicInfo;

/// seL4 `SysDebugPutChar` syscall id (from
/// `build/sel4/x86_64-debug/gen_headers/arch/api/syscall.h`).
const SYS_DEBUG_PUT_CHAR: i64 = -9;

unsafe extern "C" {
    fn y4_init_boot_ipc(boot_info: usize) -> bool;
    fn y4_get_empty_slots(
        boot_info: usize,
        start: *mut usize,
        end: *mut usize,
        count: *mut usize,
    ) -> bool;
    fn y4_count_ram_regions(
        boot_info: usize,
        region_count: *mut usize,
        first_slot: *mut usize,
    ) -> bool;
    fn y4_retype_frame(boot_info: usize, untyped_slot: usize, frame_slot: usize) -> usize;
    fn y4_map_frame(boot_info: usize, frame_slot: usize, vaddr: *mut usize) -> usize;
    fn y4_unmap_frame(frame_slot: usize) -> usize;
    fn y4_delete_frame(frame_slot: usize) -> usize;
}

/// Print the greeting and initial capability information, then idle.
unsafe extern "C" fn rust_main(boot_info: usize) -> ! {
    // SAFETY: Only the winner of the entry claim can install the initial
    // thread's TLS block. No IPC-dependent stubs run before this point.
    if !unsafe { y4_init_boot_ipc(boot_info) } {
        debug_put_string(b"Boot IPC initialization failed\n");
        idle();
    }
    debug_put_string(b"Hello, Y4\n");

    debug_put_string(b"BootInfo: 0x");
    debug_put_hex(boot_info);
    debug_put_string(b"\n");

    let (mut start, mut end, mut count) = (0, 0, 0);
    // SAFETY: seL4 maps the BootInfo frame at the address passed to _start.
    // The C helper borrows three distinct output words only for this call.
    let valid =
        unsafe { y4_get_empty_slots(boot_info, &raw mut start, &raw mut end, &raw mut count) };
    if valid {
        debug_put_string(b"BootInfo empty slots: start=");
        debug_put_decimal(start);
        debug_put_string(b" end=");
        debug_put_decimal(end);
        debug_put_string(b" count=");
        debug_put_decimal(count);
        debug_put_char(b'\n');
    } else {
        debug_put_string(b"BootInfo: invalid empty slot range\n");
    }

    let (mut region_count, mut first_slot) = (0, 0);
    // SAFETY: The BootInfo frame is still mapped and the outputs are distinct.
    let ram_valid =
        unsafe { y4_count_ram_regions(boot_info, &raw mut region_count, &raw mut first_slot) };
    if ram_valid {
        debug_put_string(b"BootInfo RAM regions >= 4 KiB: count=");
        debug_put_decimal(region_count);
        if region_count > 0 {
            debug_put_string(b" first_slot=");
            debug_put_decimal(first_slot);
        }
        debug_put_char(b'\n');
    } else {
        debug_put_string(b"BootInfo: invalid untyped range\n");
    }

    if valid && count > 0 && ram_valid && region_count > 0 {
        // SAFETY: Only this thread uses the initial IPC buffer. No slot has been
        // consumed since boot, so the first empty slot is still available.
        let error = unsafe { y4_retype_frame(boot_info, first_slot, start) };
        debug_put_string(b"Retype 4 KiB: untyped_slot=");
        debug_put_decimal(first_slot);
        debug_put_string(b" frame_slot=");
        debug_put_decimal(start);
        debug_result(error);
        if error == 0 {
            // SAFETY: Retype installed the sole frame cap in start.
            // No mappings have changed since boot.
            unsafe { probe_frame(boot_info, start) };
        }
    } else {
        debug_put_string(b"Retype skipped: need a RAM untyped and an empty slot\n");
    }

    idle()
}

fn idle() -> ! {
    loop {
        // `hlt` is ring-0 only; in ring-3 it would GP-fault and seL4
        // would restart the root task, looping the greeting forever.
        // `pause` is ring-3 safe and gives the CPU a back-off hint.
        unsafe {
            asm!("pause", options(nomem, nostack, preserves_flags));
        }
    }
}

/// Consume the newly retyped frame. Only access it between Map and Unmap.
unsafe fn probe_frame(boot_info: usize, frame_slot: usize) {
    const PATTERN: usize = 0x5934_CAFE_1234_ABCD;
    let mut addr = 0;
    // SAFETY: BootInfo is live, and addr is writable for this call.
    let map = unsafe { y4_map_frame(boot_info, frame_slot, &raw mut addr) };
    debug_put_string(b"Map 4 KiB: vaddr=0x");
    debug_put_hex(addr);
    debug_result(map);

    let mut checked = false;
    if map == 0 {
        let word = core::ptr::without_provenance_mut::<usize>(addr);
        // SAFETY: Map installed a fresh, page-aligned, read/write RAM page
        // outside Rust allocations. This thread has exclusive access.
        let value = unsafe {
            word.write_volatile(PATTERN);
            word.read_volatile()
        };
        debug_put_string(b"Readback: 0x");
        debug_put_hex(value);
        debug_put_char(b'\n');

        // SAFETY: The cap still owns this mapping. Do not use word again.
        let unmap = unsafe { y4_unmap_frame(frame_slot) };
        debug_put_string(b"Unmap 4 KiB:");
        debug_result(unmap);
        checked = value == PATTERN && unmap == 0;
    }

    // SAFETY: We own this slot even on a failed Map, readback or Unmap.
    let delete = unsafe { y4_delete_frame(frame_slot) };
    debug_put_string(b"Delete frame:");
    debug_result(delete);
    if checked && delete == 0 {
        debug_put_string(b"Frame probe: PASS\n");
    } else {
        debug_put_string(b"Frame probe: FAIL\n");
    }
}

fn debug_result(error: usize) {
    debug_put_string(b" error=");
    debug_put_decimal(error);
    debug_put_char(b'\n');
}

/// Issue one `seL4_DebugPutChar` syscall.
#[inline]
fn debug_put_char(c: u8) {
    unsafe {
        asm!(
            "mov r12, rsp",
            "syscall",
            "mov rsp, r12",
            in("rdx") SYS_DEBUG_PUT_CHAR,
            in("rdi") u64::from(c),
            in("rsi") 0_u64,
            out("rcx") _,
            out("r11") _,
            out("r12") _,
            options(nostack, preserves_flags),
        );
    }
}

fn debug_put_string(s: &[u8]) {
    for &b in s {
        debug_put_char(b);
    }
}

fn debug_put_hex(value: usize) {
    let hex = b"0123456789ABCDEF";

    for i in (0..16).rev() {
        let digit = (value >> (i * 4)) & 0xF;
        debug_put_char(hex[digit]);
    }
}

fn debug_put_decimal(value: usize) {
    if value >= 10 {
        debug_put_decimal(value / 10);
    }
    debug_put_char(b"0123456789"[value % 10]);
}

/// Panic handler — print marker + halt.
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    debug_put_string(b"\n[y4-roottask] PANIC\n");
    idle()
}
