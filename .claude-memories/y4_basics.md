---
name: y4-basics
description: "Y4 is the Type-1 Rust hypervisor (seL4-based) that hosts WaveTensor accelerators across all commercial form factors; single-license Apache-2.0; Phase B complete (mock HIU), hiu/ + lease runtime blocked on hiu_abi.md v1.0 frozen."
metadata:
  node_type: memory
  type: project
  originSessionId: 38a83459-9d91-4355-910c-062288dd88aa
  modified: 2026-10-01T04:57:43.764Z
---

**Y4** = Type-1 Rust hypervisor for WaveTensor accelerator hosts, built on seL4. Form factors: server-farm host A, special-purpose laptop, rack-mount node, handheld+dock unit, embedded SoC/SoM. All five share the same Y4 base.

**Status (2026-10-01):** Phase B complete.
- `proofs/` (Verus/Rocq/Isabelle), `boot/` (Limine v12.9.4 + seL4 16.0.0, qemu-smoke PASS), `ipc/`, `alloc/`, `capsules/` (PCIe enum) and `kernel/` (root task prints `Hello, Y4`) are all green.
- FIP = `fip/{core,arch}` (`y4-fip-core`, `y4-fip-arch`): thin facades over **portable-fip** (https://github.com/newsniper-org/portable-fip, same author, MIT OR Apache-2.0 since 2026-11-04; cargo git deps pinned by rev in workspace Cargo.toml; user decision 2026-11-01 — long-term portable-fip moves into Y4 and the standalone repo becomes its extracted version). Definition = Y4-FIP grades F1–F5 / Y4-FBIP / Y4-FIP(n) (2026-10-31). portable-fip's Verus proofs are re-verified by Y4's proofs gate (`just verus-portable-fip`, `--no-cheating -V alloc-check`, verus-fork on system Z3 4.16.0 — every Y4 Verus call is pinned to that Z3 for now). AArch64/RV64GC tested under qemu-user at idle priority (`just fip-qemu`). F2's drop side = verus-fork `vstd::alloc_check::NoDeallocDrop`, named directly in `verus!` code (user decision 2026-11-14; the old empty marker `Fip` was removed). Never re-export it (or `FipAllocator`/`FipStrictAllocator`) from any crate: verus-fork's MIR check finds those markers by visible path (`fip_mir.rs:816`), and a loaded re-exporter turned the check off — a Box-holding type's `NoDeallocDrop` impl was accepted (measured). `just verus-portable-fip` compiles the facade under Verus and runs `proofs/verus/fip-probes/no_dealloc_{pos,neg}.rs` as the guard. No consumers yet. F1 sources declared 2026-11-12: y4-alloc / y4-ipc / y4-scudo-sys carry `fip::export` + `fip::alloc_source`/`free_source` (seL4 retype boundary on the `PageBackend` / `Sel4Backend` trait declarations, pool alloc/free, scudo FFI) — gate `just fip-prelint` in `ci` (2026-11-12): workspace clean + pinned verdicts of the `fip/prelint` fixture (non-member). Sources are opaque — allocator-internal allocation is outside FIP (user principle); only a `#[fip]` function's call into the allocator counts. Pre-push hook = automatic CI (`just ci-push`: fmt · lint · test · bare-metal · msrv · fip-prelint · proofs · fip-qemu).
- Only `hiu/` is missing. It waits for `docs/hiu_abi.md` v1.0 frozen, which needs WaveTensor + Y4 sign-off and a non-zero `HIU_ABI_VERSION` (`0xFFC`) value set by the §3.10 agreement. `0x0001_0000` (`(major<<16)|minor`) is agreed (Y4 proposal, WaveTensor agreed 2026-10-05, landed in canonical 6a25359, kept through e88f6f4). **hiu_abi.md is v1.0 frozen since 2026-10-22** (joint sign-off; canon freeze sha b16fc07 / tree 2dd78f80, Y4 frozen content 783b119). `hiu/` mock-HIU and the lease runtime (Phase C) are unblocked but not started; the WaveTensor version-value commit W8 `40de875` (2026-10-26) put `0xFFC` = 0x0001_0000 and `0xF0C` = 0x0100_400A on the device, and Y4 cross-checked the RTL diff and device values on 2026-10-27 (independent verilator/iverilog run in /var/tmp; hiu_abi post-freeze fact correction 3). Real-device binding now waits only on Y4's side: a reference-shape platform registry entry and `hiu/` (the version-word Verus spec landed 2026-11-14 as `proofs/verus/src/lease/version.rs` — `version_verdict` / `hiu_shape_verdict` / `ident_action`; 212 verified).
- Phase model: `docs/phase_plan.md` (A → E). The old Phase 0–4 numbering (Linux + Rust daemon first) is historical (`docs/architecture.md` §Phase).

**License:** single Apache-2.0. Intentionally simpler than WaveTensor's multi-license split (SHL-2.1/CERN-OHL-W for HW, LGPL/BSD-2/Apache-2 for SW, CC-BY-4.0 for docs).

**SPDX header pattern** for new files:
- Rust/C: `// SPDX-License-Identifier: Apache-2.0` + `// SPDX-FileCopyrightText: 2026 윤병익 (BYUNG-IK YEUN) and Y4 contributors`
- Markdown: same with `<!-- ... -->`
- Ported code: preserve upstream SPDX line, add Y4's below.

**Phase gating:**
- HIU-touching code (`hiu/`, the lease runtime) waits for the hiu_abi freeze.
- Everything else is built against mocks.
- The original trigger ("WaveTensor RTL clears FPGA timing on the target board + Phase 0 daemon data") was replaced by "HIU ABI spec as input" (`docs/phase_plan.md` intro).

**How to apply:**
- Do not create `hiu/` as a placeholder.
- When a task touches the accelerator surface, check the hiu_abi status and the WaveTensor canonical guide first ([[wavetensor-terms]], [[y4-wavetensor-relation]]).
