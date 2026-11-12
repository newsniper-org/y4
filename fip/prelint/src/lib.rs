// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 윤병익 (BYUNG-IK YEUN) and Y4 contributors

//! Fixture of the `fip-prelint` gate: each root exercises one declared
//! allocation / free source of y4-alloc or y4-ipc (or none, as a control).
//! The verdicts are pinned in `expected.txt`; a removed mark, a lost
//! `fip::export` or a checker regression changes them.
//!
//! `<B as PageBackend>::reserve(..)` is written as a path because the `#[fip]`
//! token scan rejects any `.reserve()` method call by name (`Vec::reserve`)
//! before the MIR checker sees it.
#![no_std]
#![cfg_attr(fip_prelint, fip::export)]

use y4_alloc::PageBackend;
use y4_alloc::bump::BumpAllocator;
use y4_alloc::integrated::IntegratedAllocator;
use y4_alloc::types::{Layout, Range, VAddr};
use y4_fip_core::fip;
use y4_ipc::Sel4Backend;

/// Front end of y4-alloc (pool + scudo-backed hardened backend).
#[fip]
pub fn a_integrated(x: &mut IntegratedAllocator, l: Layout) -> bool {
    x.alloc(0, l).is_ok()
}

/// Bump pool handing out slices of a reserved range.
#[fip]
pub fn e_bump(x: &mut BumpAllocator, l: Layout) -> bool {
    x.alloc(l).is_ok()
}

/// seL4 page boundary through the trait (retype / map).
#[fip]
pub fn b_reserve<B: PageBackend>(b: &mut B) -> bool {
    <B as PageBackend>::reserve(b, 4096).is_ok()
}

/// seL4 endpoint birth (untyped retype) through the trait.
#[fip]
pub fn d_mint<S: Sel4Backend>(s: &mut S) -> bool {
    s.mint_endpoint().is_ok()
}

/// Control: pure value code only.
#[fip]
pub fn c_pure(a: VAddr, b: VAddr) -> bool {
    Range::new(a, b).is_some()
}

/// seL4 page release through the trait (unmap / revoke): a free.
#[fip]
pub fn f_release<B: PageBackend>(b: &mut B, r: Range) -> bool {
    <B as PageBackend>::release(b, r).is_ok()
}

/// One allocation allowed: Y4-FIP(1).
#[fip(1)]
pub fn g_bounded(x: &mut IntegratedAllocator, l: Layout) -> bool {
    x.alloc(0, l).is_ok()
}

/// Two allocations against a bound of one: must fail.
#[fip(1)]
pub fn h_over(x: &mut BumpAllocator, l: Layout) -> bool {
    x.alloc(l).is_ok() && x.alloc(l).is_ok()
}
