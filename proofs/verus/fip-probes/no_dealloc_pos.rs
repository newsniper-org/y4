// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 윤병익 (BYUNG-IK YEUN) and Y4 contributors

//! `just verify-portable-fip` probe — must VERIFY.  Y4 names
//! `vstd::alloc_check::NoDeallocDrop` directly (y4-fip-core docs).  With the
//! facade loaded, a Verus-checked impl on a type whose `Drop` is
//! `#[verifier::fip]` is accepted and a `#[verifier::fip]` function may drop a
//! `T: NoDeallocDrop`.  If any loaded crate re-exported the marker, verus-fork's
//! MIR lookup (`fip_mir.rs:816`) would miss it and this probe would fail.

use y4_fip_core as _;
use vstd::prelude::*;
use vstd::alloc_check::{AllocFreeDrop, NoDeallocDrop};

verus! {

pub struct Handle {
    pub id: u64,
}

impl Drop for Handle {
    #[verifier::fip]
    fn drop(&mut self)
        opens_invariants none
        no_unwind
    {
    }
}

unsafe impl AllocFreeDrop for Handle {}

unsafe impl NoDeallocDrop for Handle {}

#[verifier::fip]
fn consume<T: NoDeallocDrop>(x: T) {
}

#[verifier::fip]
fn drop_handle(h: Handle) {
    consume(h);
}

} // verus!
