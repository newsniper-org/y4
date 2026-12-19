<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- SPDX-FileCopyrightText: 2026 윤병익 (BYUNG-IK YEUN) and Y4 contributors -->

# y4-roottask — Y4 root task

The first userland program seL4 hands control to.  Phase B step 5
milestone: print **`Hello, Y4`** on the serial console. The next line
shows the virtual address of the seL4 BootInfo frame in hexadecimal.
The root task then prints the first empty slot, the exclusive end of
the range and the number of empty slots in decimal.

This crate is excluded from the main cargo workspace (`Cargo.toml` of
the workspace root, `exclude = ["proofs/verus", "kernel"]`) because it
builds for `x86_64-unknown-none` (bare metal, no `std`) — which would
derail `cargo build --workspace` if it were a member.

## Layout

```
kernel/
├── Cargo.toml                # bare-metal bin, panic=abort
├── .cargo/config.toml        # selects x86_64-unknown-none target + linker flags
├── build.rs                  # builds and links libbootinfo.a with GCC and ar
├── linker.ld                 # link at 0x40_0000, entry _start
├── src/c/bootinfo.c          # reads the initial CNode's empty slot range
└── src/main.rs               # _start (naked) → rust_main → debug_put_string + pause loop
```

## Build / boot

Run these commands from the repository root on an x86-64 Linux host
with the seL4 build dependencies available. The C helper uses the
headers from the same x86-64 debug build as the boot ISO.

```sh
just sel4-build               # configure and build seL4 for x86_64-debug
just limine-build             # build the bootloader if needed
just roottask-build           # generate libsel4 headers and build the root task
just iso-build                # repacks ISO with the roottask as a multiboot module
just qemu-smoke               # QEMU + 'Hello, Y4' assertion (Phase B step 5 gate)
just qemu-boot                # interactive QEMU
```

## seL4 ABI surface used

- **BootInfo** — seL4 passes the frame address in `rdi` on x86-64.
  `_start` preserves it as the first argument to `rust_main`. The C helper
  reads `empty.start` and `empty.end` using the seL4 headers. Check that
  the serial output reports `count = end - start`.
- **`SysDebugPutChar = -9`** — single byte to serial via `syscall`
  instruction.  Available because `boot/x86_64-debug.cmake` enables
  `KernelDebugBuild` + `KernelPrinting`.

That's the only syscall the root task uses today.  The lease
scheduler / capsule init / scheme bootstrap layers (Phase B step 6+)
extend the syscall set to `seL4_TCB_*`, `seL4_CNode_*`, etc. per the
C4 trusted-boundary table in `MEMORY/y4_ipc_alloc_preflight.md`.

## Known follow-ups

- The root task needs a fault handler endpoint. Phase B step 6
  bootstraps the cap-table to install one.
- `_start` initialises a fixed 16 KiB stack in `.bss`; the lease
  scheduler PR replaces this with a proper TCB-managed stack.
- Inspect the untyped capabilities in `seL4_BootInfo` before allocating frames.
