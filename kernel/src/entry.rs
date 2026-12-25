// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 Y4 contributors

//! One initial stack, one initial IPC buffer, one snapshot of free slots.

use core::sync::atomic::AtomicU32;

static CLAIMED: AtomicU32 = AtomicU32::new(0);

// The previous bit goes into CF. Branch before touching rsp or clobbering
// rdi (BootInfo). Never reopen the gate, even if the first probe fails.
// The hosted test uses this same prefix with a returning failure path.
macro_rules! boot_entry {
    ($($tail:tt)*) => {
        core::arch::naked_asm!(
            "lock bts dword ptr [rip + {claimed}], 0",
            "jc 2f",
            $($tail)*
            claimed = sym CLAIMED,
        )
    };
}

#[cfg(not(test))]
const STACK_SIZE: usize = 16 * 1024;

#[cfg(not(test))]
static mut INITIAL_STACK: [u8; STACK_SIZE] = [0; STACK_SIZE];

/// seL4's initial entry point. Other TCBs need their own entry and stack.
#[cfg(not(test))]
#[unsafe(no_mangle)]
#[unsafe(naked)]
unsafe extern "C" fn _start() -> ! {
    boot_entry!(
        "lea rsp, [rip + {stack} + {size}]",
        "and rsp, -16",
        "call {main}",
        // A duplicate entry cannot call Rust, even to report an error.
        "2: pause",
        "jmp 2b",
        stack = sym INITIAL_STACK,
        size = const STACK_SIZE,
        main = sym super::rust_main,
    );
}

#[cfg(test)]
#[unsafe(naked)]
extern "C" fn try_claim() -> u32 {
    boot_entry!("mov eax, 1", "ret", "2: xor eax, eax", "ret",);
}

#[test]
fn only_one_boot_owner() {
    use std::sync::Barrier;
    use std::thread;

    const THREADS: usize = 32;
    let start = Barrier::new(THREADS);
    thread::scope(|scope| {
        let workers: Vec<_> = (0..THREADS)
            .map(|_| {
                scope.spawn(|| {
                    start.wait();
                    try_claim()
                })
            })
            .collect();
        let winners: u32 = workers.into_iter().map(|t| t.join().unwrap()).sum();
        assert_eq!(winners, 1);
    });
    assert_eq!(
        try_claim(),
        0,
        "the original slot snapshot cannot be reused"
    );
}
