// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 윤병익 (BYUNG-IK YEUN) and Y4 contributors

//! 장치 식별 — `0xFFC` 판 워드 · `0xFF8` HIU_SHAPE · 결속 판정 (`docs/hiu_abi.md` §1.4 · §6
//! 「판 사전조건 major == 1」).
//!
//! - `0xFFC` HIU_ABI_VERSION(RO): `[31:16]` major · `[15:0]` minor, v1.0 = `0x0001_0000`
//!   (정본 `03-hiu.typ:1650-1652` · `e-defined.typ:505` @ `b16fc07`; 판 값 커밋 W8 `40de875` 부터 장치 값).
//!   「판 0 은 물려받은 `0x000`–`0x11F` 에 어떤 레이아웃도 약속하지 않는다」(`03-hiu.typ:1630-1638`).
//! - Y4 는 major == 1 에만 결속한다. 판 0 이나 다른 major 이면 진행하지 않는다. 기능 x 는
//!   minor ≥ x 일 때만 쓴다. v1.0 의 첫 실장치 결속은 `0x0001_0000` 에서만 하고, 뒤 minor
//!   (`0x0001_xxxx`, xxxx ≠ 0)는 Y4 가 그 minor 를 대조한 뒤에 결속한다(§0 · §1.4 — U3).
//! - 읽기 순서 `0xFFC` → `0xFF8` → `0xF0C`. Y4 는 major 1 일 때만 `0xFF8` · `0xF0C` 를
//!   해석한다 — `ident_action` 은 판이 결속 가능하지 않으면 두 워드를 보지 않는다
//!   (`ident_ignores_shape_unless_bindable`).
//! - `0xFF8`: `[7:0]` 실재 파티션 수 · `[23:8]` 파티션당 항목 용량 · `[31:24]` RO 예약.
//!   `[7:0]` 이 1–4 밖이거나 용량 0 이면 fail-closed(장치 결함). 용량은 정보다 — 정합성 판단에
//!   쓰지 않는다.
//! - 실장치 결속은 `0xF0C` 판정(`lease::step::fp_shape_verdict`)이 `Usable` 또는 `NoStep`
//!   일 때만이다.
//!
//! 「진행하지 않는다」(판 0 · 다른 major · 대조하지 않은 minor)는 장치 결함이 아니다 — 장치를
//! 결속하지 않고 두며(`IdentAction::NotBound`) `Y4Error` 변형을 더하지 않는다(`lease::window`
//! 의 `WindowAction` 과 같은 지역 동작). 장치 모순(`0xFF8` · `0xF0C`)만 `DeviceFault` 다.
//! mock 은 설정 가능한 minor 를 낸다(§6) — 대조 집합 `checked` 는 실장치 결속의 인자이고, mock ·
//! 반입 시험은 이 판정 밖이다.

use vstd::prelude::*;
use crate::error::Y4Error;
use crate::lease::step::{FpShapeVerdict, fp_shape_verdict};

verus! {

// --- `0xFFC` HIU_ABI_VERSION -------------------------------------------------

/// v1.0 의 판 워드 — `(1 << 16) | 0`.
pub const HIU_ABI_V1_0: u32 = 0x0001_0000;

/// `[31:16]` major.
pub open spec fn abi_major(w: u32) -> u32 {
    w >> 16u32
}

/// `[15:0]` minor.
pub open spec fn abi_minor(w: u32) -> u32 {
    w & 0xffffu32
}

/// 판 워드의 구성 — `(major << 16) | minor`(정본 `03-hiu.typ:1650-1652`).
pub open spec fn abi_word(major: u32, minor: u32) -> u32 {
    (major << 16u32) | minor
}

/// 해독과 구성은 서로 역이다(16 비트 필드 안에서).
pub proof fn abi_word_roundtrip(w: u32, major: u32, minor: u32)
    requires
        major < 0x1_0000,
        minor < 0x1_0000,
    ensures
        abi_major(abi_word(major, minor)) == major,
        abi_minor(abi_word(major, minor)) == minor,
        abi_word(abi_major(w), abi_minor(w)) == w,
{
    assert(major < 0x1_0000u32 ==> ((major << 16u32) | minor) >> 16u32 == major) by (bit_vector)
        requires minor < 0x1_0000u32;
    assert(minor < 0x1_0000u32 ==> ((major << 16u32) | minor) & 0xffffu32 == minor) by (bit_vector);
    assert(((w >> 16u32) << 16u32) | (w & 0xffffu32) == w) by (bit_vector);
}

/// `0xFFC` 판정.
#[derive(PartialEq, Eq, Structural)]
pub enum VersionVerdict {
    /// 판 0 — 합의 전 값, 레이아웃을 약속하지 않는다. 진행하지 않는다.
    NoLayout,
    /// major ≠ 1 (판 0 아님) — 다른 ABI 다. 진행하지 않는다.
    OtherMajor,
    /// `0x0001_0000` — v1.0 그대로. 첫 실장치 결속은 여기서만 한다.
    FirstBind,
    /// major 1 · minor ≠ 0 이고 Y4 가 그 minor 를 대조했다 — 결속한다.
    CheckedMinor,
    /// major 1 · minor ≠ 0 이고 Y4 가 그 minor 를 아직 대조하지 않았다 — 진행하지 않는다.
    UncheckedMinor,
}

/// `0xFFC` 판정. `checked` = Y4 가 대조를 마친 minor 집합(v1.0 에서는 비어 있다).
pub open spec fn version_verdict(w: u32, checked: Set<nat>) -> VersionVerdict {
    if w == 0 {
        VersionVerdict::NoLayout
    } else if abi_major(w) != 1 {
        VersionVerdict::OtherMajor
    } else if abi_minor(w) == 0 {
        VersionVerdict::FirstBind
    } else if checked.contains(abi_minor(w) as nat) {
        VersionVerdict::CheckedMinor
    } else {
        VersionVerdict::UncheckedMinor
    }
}

/// 결속해도 되는 판.
pub open spec fn version_bindable(v: VersionVerdict) -> bool {
    v == VersionVerdict::FirstBind || v == VersionVerdict::CheckedMinor
}

/// 기능 게이트: minor `x` 에 들어온 기능은 major 1 · minor ≥ x 일 때만 쓴다. v1.0 의 기능은
/// x = 0 이다.
pub open spec fn feature_ok(w: u32, x: nat) -> bool {
    abi_major(w) == 1 && abi_minor(w) as nat >= x
}

/// v1.0 의 판 워드는 (major, minor) = (1, 0) 이고 대조 집합과 무관하게 `FirstBind` 다.
pub proof fn abi_v1_0_decode(checked: Set<nat>)
    ensures
        abi_major(HIU_ABI_V1_0) == 1,
        abi_minor(HIU_ABI_V1_0) == 0,
        abi_word(1, 0) == HIU_ABI_V1_0,
        version_verdict(HIU_ABI_V1_0, checked) == VersionVerdict::FirstBind,
        feature_ok(HIU_ABI_V1_0, 0),
        forall|x: nat| x > 0 ==> !#[trigger] feature_ok(HIU_ABI_V1_0, x),
{
    assert(0x0001_0000u32 >> 16u32 == 1u32) by (bit_vector);
    assert(0x0001_0000u32 & 0xffffu32 == 0u32) by (bit_vector);
    assert((1u32 << 16u32) | 0u32 == 0x0001_0000u32) by (bit_vector);
}

/// `FirstBind` 는 정확히 `0x0001_0000` 이다 — 첫 실장치 결속은 그 값에서만 한다.
pub proof fn first_bind_iff_v1_0(w: u32, checked: Set<nat>)
    ensures
        (version_verdict(w, checked) == VersionVerdict::FirstBind) <==> w == HIU_ABI_V1_0,
{
    assert((w >> 16u32 == 1u32 && w & 0xffffu32 == 0u32) <==> w == 0x0001_0000u32) by (bit_vector);
}

/// 판 0 의 major 는 0 이다 — 판 0 은 `OtherMajor` 와 겹치지 않는 별도 판정이다.
pub proof fn version_zero_no_layout(checked: Set<nat>)
    ensures
        abi_major(0) == 0,
        version_verdict(0, checked) == VersionVerdict::NoLayout,
        !version_bindable(version_verdict(0, checked)),
        forall|x: nat| !#[trigger] feature_ok(0, x),
{
    assert(0u32 >> 16u32 == 0u32) by (bit_vector);
}

/// 망라: 다섯 판정은 각각 입력 술어와 동치이고, 결속 가능한 판은 major 1 이며 minor 가 0 이거나
/// 대조된 것이다. 결속 가능한 판에서는 v1.0 의 기능(x = 0)을 쓸 수 있다.
pub proof fn version_verdict_exhaustive(w: u32, checked: Set<nat>)
    ensures
        ({
            let v = version_verdict(w, checked);
            let maj = abi_major(w);
            let min = abi_minor(w);
            &&& (v == VersionVerdict::NoLayout) <==> w == 0
            &&& (v == VersionVerdict::OtherMajor) <==> (w != 0 && maj != 1)
            &&& (v == VersionVerdict::FirstBind) <==> (maj == 1 && min == 0)
            &&& (v == VersionVerdict::CheckedMinor) <==> (maj == 1 && min != 0 && checked.contains(
                min as nat))
            &&& (v == VersionVerdict::UncheckedMinor) <==> (maj == 1 && min != 0
                && !checked.contains(min as nat))
            &&& version_bindable(v) <==> (maj == 1 && (min == 0 || checked.contains(min as nat)))
            &&& version_bindable(v) ==> feature_ok(w, 0)
        }),
{
    assert(w == 0u32 ==> w >> 16u32 == 0u32) by (bit_vector);
}

/// 기능 게이트는 아래로 닫혀 있다 — minor x 의 기능을 쓸 수 있으면 그 전의 기능도 쓸 수 있다.
pub proof fn feature_ok_downward(w: u32, x: nat, y: nat)
    requires
        feature_ok(w, x),
        y <= x,
    ensures
        feature_ok(w, y),
{
}

// --- `0xFF8` HIU_SHAPE --------------------------------------------------------

/// HIU_SHAPE 의 정의된 비트 — `[23:8]` 용량 · `[7:0]` 파티션 수(`[31:24]` RO 예약은 가린다 —
/// `0xF0C` 의 `FP_SHAPE_DEFINED` 와 같은 읽기 규칙, E.1.1 2항).
pub const HIU_SHAPE_DEFINED: u32 = 0x00ff_ffff;

/// 참조 형상(파티션 4 × 칸 16)의 읽기 — `0x0000_1004`(3.9 `03-hiu.typ:1556`, RTL 사실 — 규범
/// 아님; 판 0 장치도 이 값을 낸다).
pub const HIU_SHAPE_RTL_REFERENCE: u32 = 0x0000_1004;

/// `[7:0]` 실재 파티션 수.
pub open spec fn hiu_shape_parts(w: u32) -> u32 {
    w & 0xffu32
}

/// `[23:8]` 파티션당 항목 용량(파티션마다 다르면 최솟값) — 정보.
pub open spec fn hiu_shape_cap(w: u32) -> u32 {
    (w >> 8u32) & 0xffffu32
}

/// `0xFF8` 판정. major 1 일 때만 부른다.
#[derive(PartialEq, Eq, Structural)]
pub enum HiuShapeVerdict {
    /// 1 ≤ 파티션 수 ≤ 4 · 용량 ≠ 0.
    Ok,
    /// 파티션 수가 1–4 밖(0 = 「표면 없음」 포함)이거나 용량 0 — 장치 결함, fail-closed.
    Contradiction,
}

pub open spec fn hiu_shape_verdict(w: u32) -> HiuShapeVerdict {
    let n = hiu_shape_parts(w);
    if 1 <= n && n <= 4 && hiu_shape_cap(w) != 0 {
        HiuShapeVerdict::Ok
    } else {
        HiuShapeVerdict::Contradiction
    }
}

/// 예약 `[31:24]` 을 가려도 해독과 판정이 같다.
pub proof fn hiu_shape_masks_reserved(w: u32)
    ensures
        hiu_shape_parts(w & HIU_SHAPE_DEFINED) == hiu_shape_parts(w),
        hiu_shape_cap(w & HIU_SHAPE_DEFINED) == hiu_shape_cap(w),
        hiu_shape_verdict(w & HIU_SHAPE_DEFINED) == hiu_shape_verdict(w),
{
    assert((w & 0x00ff_ffffu32) & 0xffu32 == w & 0xffu32) by (bit_vector);
    assert(((w & 0x00ff_ffffu32) >> 8u32) & 0xffffu32 == (w >> 8u32) & 0xffffu32) by (bit_vector);
}

/// 참조 형상 `0x0000_1004` 은 (파티션 4, 용량 16) 이고 `Ok` 다.
pub proof fn hiu_shape_reference()
    ensures
        hiu_shape_parts(HIU_SHAPE_RTL_REFERENCE) == 4,
        hiu_shape_cap(HIU_SHAPE_RTL_REFERENCE) == 16,
        hiu_shape_verdict(HIU_SHAPE_RTL_REFERENCE) == HiuShapeVerdict::Ok,
{
    assert(0x0000_1004u32 & 0xffu32 == 4u32) by (bit_vector);
    assert((0x0000_1004u32 >> 8u32) & 0xffffu32 == 16u32) by (bit_vector);
}

/// 워드 0(「표면 없음」)은 major 1 장치에서 결함이다.
pub proof fn hiu_shape_zero_contradicts()
    ensures
        hiu_shape_verdict(0) == HiuShapeVerdict::Contradiction,
{
    assert(0u32 & 0xffu32 == 0u32) by (bit_vector);
}

// --- 결속 판정 (`0xFFC` → `0xFF8` → `0xF0C`) -----------------------------------

/// 장치 식별의 동작.
#[derive(PartialEq, Eq, Structural)]
pub enum IdentAction {
    /// 결속한다 — step 기능 포함(`0xF0C` `Usable`).
    Bind,
    /// 결속한다 — step 기능 없음(`0xF0C` `NoStep`, 적재 생략).
    BindNoStep,
    /// 결속하지 않는다 — 판 0 · 다른 major · 대조하지 않은 minor. 장치 결함이 아니다.
    NotBound,
    /// 장치 모순 — 이 오류로 멈춘다(`DeviceFault`).
    Fail(Y4Error),
}

/// 장치 식별: 세 워드를 읽기 순서대로 판정한다. `checked` = 대조한 minor 집합, `reg` = 플랫폼
/// 레지스트리의 (P, stepMax).
pub open spec fn ident_action(
    ver: u32,
    shape: u32,
    fps: u32,
    checked: Set<nat>,
    reg: Option<(nat, nat)>,
) -> IdentAction {
    if !version_bindable(version_verdict(ver, checked)) {
        IdentAction::NotBound
    } else if hiu_shape_verdict(shape) == HiuShapeVerdict::Contradiction {
        IdentAction::Fail(Y4Error::DeviceFault)
    } else {
        match fp_shape_verdict(fps, reg) {
            FpShapeVerdict::Usable => IdentAction::Bind,
            FpShapeVerdict::NoStep => IdentAction::BindNoStep,
            FpShapeVerdict::Contradiction => IdentAction::Fail(Y4Error::DeviceFault),
        }
    }
}

/// 결속하는 동작.
pub open spec fn ident_binds(a: IdentAction) -> bool {
    a == IdentAction::Bind || a == IdentAction::BindNoStep
}

/// 읽기 순서: 판이 결속 가능하지 않으면 `0xFF8` · `0xF0C` 를 해석하지 않는다 — 동작은 두 워드와
/// 레지스트리에 의존하지 않고 `NotBound` 다.
pub proof fn ident_ignores_shape_unless_bindable(
    ver: u32,
    shape: u32,
    fps: u32,
    shape2: u32,
    fps2: u32,
    checked: Set<nat>,
    reg: Option<(nat, nat)>,
    reg2: Option<(nat, nat)>,
)
    requires
        !version_bindable(version_verdict(ver, checked)),
    ensures
        ident_action(ver, shape, fps, checked, reg) == IdentAction::NotBound,
        ident_action(ver, shape, fps, checked, reg) == ident_action(ver, shape2, fps2, checked, reg2),
{
}

/// 결속의 필요조건: major 1, minor 가 0 이거나 대조됨, `0xFF8` 이 1–4 파티션 · 용량 ≠ 0,
/// `0xF0C` 판정이 `Usable` 또는 `NoStep`.
pub proof fn ident_bind_requires(
    ver: u32,
    shape: u32,
    fps: u32,
    checked: Set<nat>,
    reg: Option<(nat, nat)>,
)
    requires
        ident_binds(ident_action(ver, shape, fps, checked, reg)),
    ensures
        abi_major(ver) == 1,
        abi_minor(ver) == 0 || checked.contains(abi_minor(ver) as nat),
        feature_ok(ver, 0),
        1 <= hiu_shape_parts(shape) <= 4,
        hiu_shape_cap(shape) != 0,
        fp_shape_verdict(fps, reg) == FpShapeVerdict::Usable || fp_shape_verdict(fps, reg)
            == FpShapeVerdict::NoStep,
{
    version_verdict_exhaustive(ver, checked);
}

/// v1.0 의 첫 실장치 결속(대조한 minor 없음)은 판 워드가 정확히 `0x0001_0000` 일 때만이다.
pub proof fn first_real_bind_only_v1_0(
    ver: u32,
    shape: u32,
    fps: u32,
    reg: Option<(nat, nat)>,
)
    requires
        ident_binds(ident_action(ver, shape, fps, Set::<nat>::empty(), reg)),
    ensures
        ver == HIU_ABI_V1_0,
{
    first_bind_iff_v1_0(ver, Set::<nat>::empty());
}

/// 망라 · 처분: 장치 식별은 `LeaseInvariant` 에 이르지 않는다(Y4 쪽 증거가 없다), `DeviceFault` 는
/// 결속 가능한 판에서 `0xFF8` 또는 `0xF0C` 모순일 때뿐이다, 동작은 네 갈래 중 하나다.
pub proof fn ident_action_exhaustive(
    ver: u32,
    shape: u32,
    fps: u32,
    checked: Set<nat>,
    reg: Option<(nat, nat)>,
)
    ensures
        ({
            let a = ident_action(ver, shape, fps, checked, reg);
            let vb = version_bindable(version_verdict(ver, checked));
            let bad = hiu_shape_verdict(shape) == HiuShapeVerdict::Contradiction || fp_shape_verdict(
                fps,
                reg,
            ) == FpShapeVerdict::Contradiction;
            &&& a != IdentAction::Fail(Y4Error::LeaseInvariant)
            &&& (a == IdentAction::NotBound) <==> !vb
            &&& (a == IdentAction::Fail(Y4Error::DeviceFault)) <==> (vb && bad)
            &&& ident_binds(a) <==> (vb && !bad)
            &&& (a == IdentAction::NotBound || a == IdentAction::Fail(Y4Error::DeviceFault)
                || ident_binds(a))
        }),
{
}

/// 참조 장치(판 값 커밋 W8 `40de875` 의 장치 값 — `0xFFC` = `0x0001_0000` · `0xFF8` =
/// `0x0000_1004` · `0xF0C` = `0x0100_400A`)는 레지스트리가 없거나 (P, stepMax) = (10, 32) 이면
/// step 기능을 포함해 결속되고, 다른 레지스트리면 `DeviceFault` 다.
pub proof fn ident_reference_device(rp: nat, rsm: nat)
    ensures
        ident_action(
            HIU_ABI_V1_0,
            HIU_SHAPE_RTL_REFERENCE,
            crate::lease::step::FP_SHAPE_RTL_REFERENCE,
            Set::<nat>::empty(),
            None,
        ) == IdentAction::Bind,
        (ident_action(
            HIU_ABI_V1_0,
            HIU_SHAPE_RTL_REFERENCE,
            crate::lease::step::FP_SHAPE_RTL_REFERENCE,
            Set::<nat>::empty(),
            Some((rp, rsm)),
        ) == IdentAction::Bind) <==> (rp == 10 && rsm == 32),
        (ident_action(
            HIU_ABI_V1_0,
            HIU_SHAPE_RTL_REFERENCE,
            crate::lease::step::FP_SHAPE_RTL_REFERENCE,
            Set::<nat>::empty(),
            Some((rp, rsm)),
        ) == IdentAction::Fail(Y4Error::DeviceFault)) <==> !(rp == 10 && rsm == 32),
{
    abi_v1_0_decode(Set::<nat>::empty());
    hiu_shape_reference();
    crate::lease::step::fp_shape_reference(rp, rsm);
}

} // verus!
