// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 윤병익 (BYUNG-IK YEUN) and Y4 contributors

//! Y4 Verus specifications.
//!
//! Module layout (Phase B step 3 onwards):
//!
//! ```text
//! src/
//! ├── lib.rs        ← this file (declares the module hierarchy)
//! ├── error.rs      ← common Y4Error enum (C3)
//! ├── ipc/          ← scheme + LWKT msgport hybrid (I-P2)
//! │   ├── mod.rs
//! │   ├── scheme.rs
//! │   ├── msgport.rs
//! │   ├── consistency.rs
//! │   └── README.md
//! ├── alloc/        ← DragonFly SLAB + LLVM scudo (A-P1)
//! │   ├── mod.rs
//! │   ├── state.rs
//! │   ├── slab.rs
//! │   ├── scudo.rs
//! │   ├── boundary.rs
//! │   └── README.md
//! ├── capsules/     ← Tock-style isolation + PCIe/USB/CXL (Phase B step 4)
//! │   ├── mod.rs
//! │   ├── state.rs
//! │   ├── isolation.rs
//! │   ├── pcie.rs
//! │   ├── usb.rs
//! │   ├── cxl.rs
//! │   └── README.md
//! ├── kernel/       ← seL4 root-task + cap bootstrap (Phase B step 5+)
//! └── lease/        ← LeaseCap I1–I7 (deferred — needs hiu_abi v1.0);
//!     ├── mod.rs        early: canonical-fixed Y4-side specs
//!     ├── lbid.rs       LBID proxied-write precondition
//!     ├── lnid.rs       LNID proxied-write precondition
//!     ├── step.rs       FP_PROG/FP_BIND/FP_SHAPE + step slot ledger + FP gate
//!     ├── nonce.rs      FAULT_STATUS[12] origin attribution
//!     ├── window.rs     global configuration window verdict (W = [5][6][7][15])
//!     ├── version.rs    0xFFC version word + 0xFF8 shape + binding verdict
//!     └── active_part.rs  0xE14 switch / boot / probe readback classification
//! ```
//!
//! All `proof fn ... ensures true {}` are placeholders that establish
//! the invariant catalog as machine-checked names.  Bodies are filled
//! in by subsequent PRs (formal-first per CLAUDE.md §6.6).

use vstd::prelude::*;

pub mod error;
pub mod alloc;
pub mod ipc;
pub mod capsules;
pub mod amdv;
pub mod lease;

verus! {

/// Trivial smoke proof retained from the harness scaffolding.
proof fn placeholder_trivial()
    ensures 1nat + 1nat == 2nat
{
}

} // verus!
