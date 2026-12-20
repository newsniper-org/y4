<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- SPDX-FileCopyrightText: 2026 윤병익 (BYUNG-IK YEUN) and Y4 contributors -->

# y4-roottask — Y4 root task

The first userland program seL4 hands control to.  Phase B step 5
milestone: print **`Hello, Y4`** on the serial console. The next line
shows the virtual address of the seL4 BootInfo frame in hexadecimal.
The root task then prints the first empty slot, the exclusive end of
the range and the number of empty slots in decimal. The next line counts
normal RAM regions of at least 4 KiB and, if any qualify, shows the
first matching untyped capability slot. If both resources are available,
the root task requests one 4 KiB frame and prints the result before idling.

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
├── src/c/bootinfo.c          # reads BootInfo and retypes one RAM frame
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
  the empty slot line reports `count = end - start`. For the RAM count,
  each `untypedList[i]` with `isDevice == 0` and `sizeBits >= 12` counts
  once. Its capability occupies slot `untyped.start + i`.
- **`seL4_Untyped_Retype`** — the single-threaded root task supplies
  `BootInfo.ipcBuffer` to the inline libsel4 stubs using a single global
  pointer. This needs per-thread storage before adding threads. Check
  that the Retype line reports `untyped_slot` equal to `first_slot`,
  `frame_slot` equal to the initial empty `start`, and `error=0`.
  On success the destination holds an unmapped frame capability.
  BootInfo is a snapshot and still lists that slot as initially empty.
- **`SysDebugPutChar = -9`** — single byte to serial via `syscall`
  instruction.  Available because `boot/x86_64-debug.cmake` enables
  `KernelDebugBuild` + `KernelPrinting`.

## Known follow-ups

- The root task needs a fault handler endpoint. Phase B step 6
  bootstraps the cap-table to install one.
- `_start` initialises a fixed 16 KiB stack in `.bss`; the lease
  scheduler PR replaces this with a proper TCB-managed stack.
- Map the new frame, check a write and read, then unmap it and release the slot.
