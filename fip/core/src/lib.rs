// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 윤병익 (BYUNG-IK YEUN) and Y4 contributors

//! # y4-fip-core — Y4-FIP 정의 + portable-fip facade
//!
//! Koka 의 Perceus/FP²(Lorenzen · Leijen · Swierstra, ICFP'23)에서 차용한
//! "fully in-place" 규율의 Y4 정의(**Y4-FIP**)와, 그 정의를 실현하는
//! [portable-fip](https://github.com/newsniper-org/portable-fip) 의 재수출이다
//! (사용자 결정 2026-11-01 — 장기적으로 portable-fip 은 Y4 안으로 들어오고 독립
//! 저장소는 그 추출판이 된다).  Y4 의 소비자는 이 크레이트만 문다 — portable-fip 을
//! Y4 안으로 들일 때 소비자 코드는 바뀌지 않는다.
//!
//! 설계 근거: `docs/design_decisions.md` §2.1 · `.claude-notes/fip-vs-portable-fip-comparison.md`.
//!
//! ## Y4-FIP 정의 (2026-10-31 사용자 결정)
//!
//! 함수 `f` 는 다음 다섯을 모두 만족할 때 **Y4-FIP** 다.
//!
//! - **F1 할당 0** — `f` 의 전이적 호출 그래프(넘겨받은 클로저 포함)가 할당
//!   원천을 부르지 않는다.  할당 원천 = Rust 전역 할당자, `y4-alloc` API,
//!   seL4 untyped retype.
//! - **F2 해제 0** — `f` 가 소비하는 owned 값의 drop 이 자원을 해제하지 않는다.
//! - **F3 정적 스택 상한** — 직접 · 간접 재귀가 없다(호출 그래프가 DAG).
//! - **F4 고유성** — 변형 대상은 `&mut` 이거나 by-value owned 다.
//! - **F5 고차 인자** — 넘겨받는 함수 · 클로저도 Y4-FIP 다.
//!
//! 완화 등급: **Y4-FBIP**(F2 · F3 해제) · **Y4-FIP(n)**(할당 n 회까지).
//!
//! ## portable-fip 대응과 강제 수준
//!
//! | Y4-FIP | portable-fip | 강제 |
//! |---|---|---|
//! | F1 | [`macro@fip`] | 매크로(본문 토큰의 할당 원천) · strict 인증서 · `fip-prelint`(MIR) |
//! | F2 | [`macro@fip`] (FBIP 아님) | `fip-prelint` 의 "may free" |
//! | F3 | [`macro@fip`], `#[fip(N)]` | 매크로(직접 재귀) · Verus(비순환) · `fip-prelint`(MIR 순환) |
//! | F4 | — | 검사 없음(`Cell`/`RefCell` 은 빠져나간다) |
//! | F5 | `param(g = K)` · [`fip_strict::FipFn`] · [`fip_fn!`] | strict 의 `FipBound` 컴파일 시 검사 · `fip-prelint` |
//! | Y4-FBIP | [`macro@fbip`] | 할당 원천 거부, 해제 · 재귀 허용 — 같은 뜻 |
//! | Y4-FIP(n) | `#[fip(N)]` | 상한 N |
//! | Y4-FIP, 고차 인자 없음 (F1–F3 + 무unwind) | `#[fip(total)]` = strict · 상한 0 · `panic_macros = false` | Verus 빌드에서 생성 계약(`allocates 0` · `#[verifier::fip(strict)]` 해제 0 · 상수 스택 · `no_unwind`), 일반 빌드는 매크로 · `fip-prelint` |
//!
//! `#[fip(strict)]` 은 `#[fip(strict = true)]` 와 같고, Verus 빌드에서는 `allocates N`
//! 계약을 만든다(portable-fip phase 5).  `total` 은 callable 인자를 받지 못한다.
//!
//! **F2 의 drop 쪽 — `vstd::alloc_check::NoDeallocDrop` 를 직접 쓴다**(사용자 결정
//! 2026-11-14 — 옛 선언용 marker `Fip` 를 지우고 대신한다).  verus-fork `-V alloc-check`
//! 는 `#[verifier::fip]` 함수가 정상 반환 경로에서 drop 하는 값이 drop glue 가 없거나 이
//! 트레이트를 구현할 것을 요구하고, `unsafe impl NoDeallocDrop for X` 는 「`X` 가 `Box`
//! 가 아니고, 자기 `Drop` 이 있으면 `#[verifier::fip]` 이고, 필드마다 drop glue 가 없거나
//! `NoDeallocDrop`」일 때만 받는다(verus-fork `904176c` `source/vstd/alloc_check.rs:142-153`
//! · `source/rust_verify/src/fip_mir.rs:281-283`, 컴파일된 MIR 위 — unwind 경로는 밖).
//! 상위 트레이트 `AllocFreeDrop` 이 F1 의 drop 쪽이다.  Verus 전용이라 `verus!` 안에서
//! `vstd::alloc_check::NoDeallocDrop` 경로로 쓴다:
//!
//! ```ignore
//! verus! {
//!     unsafe impl vstd::alloc_check::AllocFreeDrop for Handle {}
//!     unsafe impl vstd::alloc_check::NoDeallocDrop for Handle {}
//! }
//! ```
//!
//! **이 크레이트는 그것을 재수출하지 않는다 — 재수출하면 검사가 꺼진다.** verus-fork 의
//! MIR 검사는 마커를 `tcx.def_path_str(..) == "vstd::alloc_check::NoDeallocDrop"` 로 찾는데
//! (`fip_mir.rs:816`; `FipAllocator` · `FipStrictAllocator` 도 `:32` · `:35`), 그 트레이트를
//! 공개 재수출하는 크레이트가 로드되면 보이는 경로가 바뀌어 마커를 못 찾는다.  측정
//! (2026-11-14, 이 크레이트에 `pub use vstd::alloc_check::NoDeallocDrop;` 를 두고 vstd 경로로
//! 쓴 탐침): `Box<u64>` 필드 타입의 `unsafe impl NoDeallocDrop` 이 **받아들여지고**(fail-open)
//! `T: NoDeallocDrop` 인 값의 drop 은 거부됐다.  재수출이 없으면 같은 탐침이 각각 거부 ·
//! 통과한다.  `AllocFreeDrop` 은 vir 쪽에서 정규 경로로 비교하므로 portable-fip 의 재수출이
//! 안전하다.  verus-fork 가 그 비교를 고치기 전에는 어느 의존 크레이트도 이 셋을 재수출하면
//! 안 된다(portable-fip `f714613` 은 셋 다 재수출하지 않는다).
//!
//! **F1 의 할당 원천:** portable-fip `fip-prelint` 은 전역 할당자 · `GlobalAlloc` /
//! `Allocator` 구현 · C 할당 함수에 더해 `fip::alloc_source` / `fip::free_source` 로
//! 선언한 함수를 할당 · 해제 원천으로 센다(비교 문서 §8-G 가 portable-fip 쪽에서
//! 구현됨).  Y4 는 2026-11-12 에 선언했다: `y4-alloc` · `y4-ipc` · `y4-scudo-sys` 가
//! `fip::export` 를 두고, seL4 untyped retype 경계인 `PageBackend::reserve` /
//! `release` · `Sel4Backend::mint_endpoint` / `revoke_endpoint`(trait 선언 — 모든
//! 구현과 제네릭 호출에 미침), 풀의 `alloc` / `free`(bump · slab · hardened ·
//! integrated · scudo), scudo FFI 진입점이 할당 · 해제 원천이다.  탐침 측정: 표식
//! 전에는 bump 풀 할당이 `#[fip]` 를 통과(거짓 통과)했고, 표식 뒤에는 위 경로가 모두
//! 할당 / 해제 오류이며 순수 코드는 통과한다.
//!
//! ## 재수출
//!
//! - 조합자: [`compact`] · [`compact_map`] · [`dedup_by`] · [`map_in_place`] ·
//!   [`swap`] · [`update`] · [`replace`] 와 [`strict`] 판(인증된 `FipFn` 만 받음).
//!   상태 전달판 [`map_in_place_st`] · [`compact_map_st`] 는 상태를 `FnMut` 캡처가
//!   아니라 값(`Fn(S, T) -> (S, ..)`)으로 넘긴다 — Verus 가 `FnMut` 호출이 캡처 상태에
//!   한 일을 모델링하지 않아서, 값으로 넘겨야 중간 상태가 모두 사후조건에 이름을 갖는다.
//!   callable 이 panic 하면 슬라이스에는 유효한 값만 남는다(이동된 값 · 이중 drop 없음
//!   — 각 함수의 `# Panics` 절).
//!   모든 공개 함수가 portable-fip 에서 Verus(`--no-cheating`)로 증명됐고, Y4 의
//!   proofs 게이트가 **핀한 rev 의 그 증명을 Y4 의 verus-fork(Z3 4.16.0)로 다시
//!   돌린다**(`just verus-portable-fip`).
//! - 자리값은 `Default` 가 아니라 호출자가 주는 `hole` 이다 — capability 토큰을
//!   자리값 때문에 만들어 낼 일이 없다.
//! - 매크로: [`macro@fip`] · [`macro@fbip`] · [`macro@fip_impl`] · [`macro@fip_trait`]
//!   (trait 메서드의 strict 계약) · [`macro@fip_extern`] · [`macro@fip_cert`] ·
//!   [`macro@fip_exclude`](FFI 함수의 인증 · 제외) · [`fip_fn!`].  strict 코드의 핵심
//!   함수(`core::mem::swap` 등)는 절대 경로(`::core::…`)로 써야 한다 — 지역 모듈
//!   `core` 가 감사된 함수를 가로채지 못하게.
//!   **strict 모드**(`#[fip(strict = true, …)]`)가 만드는 코드는 기본으로 `::fip_strict`
//!   를 참조한다.  facade 만 무는 크레이트는 `crate = y4_fip_core::fip_strict` 인자로
//!   이 크레이트의 재수출을 가리킨다(`#[fip]` · `#[fip_impl]` · `fip_fn!` 모두,
//!   portable-fip `9e2478a` 부터).  인자를 빼려면 `fip-strict` 에 직접 의존한다
//!   (`fip-strict.workspace = true`).
//!
//!   ```
//!   use y4_fip_core::fip;
//!
//!   #[fip(strict = true, crate = y4_fip_core::fip_strict)]
//!   pub fn swap2(a: &mut u8, b: &mut u8) {
//!       ::core::mem::swap(a, b)
//!   }
//!
//!   let (mut a, mut b) = (1, 2);
//!   swap2(&mut a, &mut b);
//!   assert_eq!((a, b), (2, 1));
//!   ```
//! - [`fip_strict`] — strict 인증서 · `FipFn` · `FipBound` · `Certified`.
//!
//! ## 예
//!
//! ```
//! use y4_fip_core::{compact, fip};
//!
//! /// 짝수만 남긴다 — 할당 · 재귀 없음.
//! #[fip]
//! pub fn keep_even(xs: &mut [u32]) -> usize {
//!     compact(xs, |v: &u32| v % 2 == 0)
//! }
//!
//! let mut xs = [1, 2, 3, 4];
//! assert_eq!(keep_even(&mut xs), 2);
//! ```
//!
//! `#[fip]` 는 본문의 할당 원천을 거부한다(facade 를 거쳐도 같다):
//! ```compile_fail
//! extern crate alloc;
//! #[y4_fip_core::fip]
//! pub fn boxed(x: u32) -> alloc::boxed::Box<u32> {
//!     alloc::boxed::Box::new(x)
//! }
//! ```
//! 재귀도 거부한다(F3):
//! ```compile_fail
//! #[y4_fip_core::fip]
//! pub fn down(n: u32) -> u32 {
//!     if n == 0 { 0 } else { down(n - 1) }
//! }
//! ```
//!
//! ## 보장하지 않는 것
//!
//! - 조합자는 alloc-transparent 다: 넘겨받은 클로저가 할당하면 그 할당은 일어난다
//!   (strict 판은 상한 0 인 인증된 callable 만 받는다).
//! - core-only(`no_std` · `alloc` 미사용) 크레이트 경계는 F1 의 부분 필요조건일 뿐
//!   보장이 아니다.
//! - 조합자의 꼬리(버린 원소)는 순서가 섞인 채 살아 있는 owned 값으로 남는다 — drop
//!   되지 않는다.  `T` 가 capability 토큰이면 꼬리를 다시 쓰지 않도록 주의한다(이
//!   계약의 강제 방식은 결정 대기).

#![no_std]
#![cfg_attr(fip_prelint, fip::export)]
#![forbid(unsafe_code)]

pub use fip_core::*;
pub use fip_macros::{fbip, fip, fip_cert, fip_exclude, fip_extern, fip_fn, fip_impl, fip_trait};
pub use fip_strict;

#[cfg(test)]
mod tests {
    extern crate std;
    use std::vec;

    #[test]
    fn compact_keeps_in_order() {
        let mut xs = [1, 2, 3, 4, 5, 6];
        let n = crate::compact(&mut xs, |v: &i32| v % 2 == 0);
        assert_eq!(&xs[..n], &[2, 4, 6]);
    }

    #[test]
    fn dedup_by_consecutive_only() {
        let mut xs = [1, 1, 2, 1, 1];
        let n = crate::dedup_by(&mut xs, |a: &i32, b: &i32| a == b);
        assert_eq!(&xs[..n], &[1, 2, 1]);
    }

    #[test]
    fn update_takes_a_hole_not_default() {
        // `String`/`Vec` 처럼 `Default` 가 있는 타입이라도 자리값은 호출자가 준다.
        let mut v = vec![1u8, 2];
        let hole = crate::update(&mut v, vec![], |mut x| {
            x.push(3);
            x
        });
        assert_eq!(v, [1, 2, 3]);
        assert_eq!(hole, std::vec::Vec::<u8>::new());
    }

    #[test]
    fn map_in_place_returns_the_hole() {
        let mut xs = [1u32, 2, 3];
        let hole = crate::map_in_place(&mut xs, 0, |x| x * 10);
        assert_eq!((xs, hole), ([10, 20, 30], 0));
    }

    #[test]
    fn compact_map_transforms_and_filters() {
        let mut xs = [1u32, 2, 3, 4];
        let (n, hole) = crate::compact_map(&mut xs, 0, |x| (x + 100, x % 2 == 0));
        assert_eq!((&xs[..n], hole), (&[102, 104][..], 0));
    }

    #[test]
    fn map_in_place_st_threads_state_in_order() {
        // 이전 `fip_map!` 의 상태 전달 기대값([11, 12, 13])을 상태 전달판으로.
        let mut xs = [0u32; 3];
        let (s, hole) = crate::map_in_place_st(&mut xs, 0, 10u32, |c, _| (c + 1, c + 1));
        assert_eq!((xs, s, hole), ([11, 12, 13], 13, 0));
    }

    #[test]
    fn compact_map_st_counts_kept() {
        let mut xs = [1u32, 2, 3, 4];
        let (n, odd, hole) = crate::compact_map_st(&mut xs, 0, 0u32, |c, v| {
            if v % 2 == 1 {
                (c + 1, v * 10 + c, true)
            } else {
                (c, v, false)
            }
        });
        assert_eq!((&xs[..n], odd, hole), (&[10, 31][..], 2, 0));
    }
}
