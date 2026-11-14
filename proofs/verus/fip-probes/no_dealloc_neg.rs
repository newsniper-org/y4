// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 윤병익 (BYUNG-IK YEUN) and Y4 contributors

//! `just verify-portable-fip` probe — must be REJECTED with "this
//! `NoDeallocDrop` impl is not accepted".  A type holding a `Box` frees on
//! drop, so marking it `NoDeallocDrop` breaks F2.  Measured 2026-11-14: with a
//! crate re-exporting the marker loaded, verus-fork accepted this impl
//! (fail-open) — this probe is the guard.

use y4_fip_core as _;
use vstd::prelude::*;
use vstd::alloc_check::{AllocFreeDrop, NoDeallocDrop};

verus! {

pub struct Holder {
    pub b: Box<u64>,
}

unsafe impl AllocFreeDrop for Holder {}

unsafe impl NoDeallocDrop for Holder {}

} // verus!
