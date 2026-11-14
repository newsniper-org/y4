<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- SPDX-FileCopyrightText: 2026 윤병익 (BYUNG-IK YEUN) and Y4 contributors -->

# `fip/isa-subcrates` 브랜치 점검 — 미결 항목 (2026-10-02)

> **갱신 (2026-10-02):** rustc 1.98 정합(`8ed1f70`)으로 §0 fmt 실패와 §1-2 prefetch 가
> 해소됐고, 브랜치는 main 으로 port 됐다(브랜치는 유지). `fip/` 는 CLAUDE.md §5 ·
> README 레이아웃에 등재했다(§3-3 일부). 나머지 항목은 미결 그대로다.

> **갱신 (2026-11-14) — §4-1 기록 · §4-2 사실 확인.**
> - **§4-1 (닫힘 · 기록):** 사용자 재확인 「aarch64와 riscv64 크레이트도 워크스페이스에 두고」 — 2026-10-31 결정 (6)
>   그대로다. 지금 형태는 크레이트 셋이 아니라 `fip/arch` 하나(`y4-fip-arch`, portable-fip `fip-arch` 의 facade ·
>   `cfg(target_arch)` 로 x86_64 · AArch64 · RV64 를 고름)이고 `bare-metal` · `fip-qemu` 게이트가 지킨다. D2 와의
>   긴장은 명시적 예외로 적었다 — `CLAUDE.md` §8 「Target architecture」 · `docs/hw_mechanism_abstraction.md` §5 3단계.
> - **§4-2 (사실 확인 — 형태 결정은 아직):** 사용자 지시 「`Fip` 마커 트레이트의 의미는 portable-fip 의 소스코드와
>   여기서 pin 하고 있는 verus fork 의 소스코드를 직접 읽어서 확인」. 읽은 것: portable-fip `f714613`
>   (`~/.cargo/git/checkouts/portable-fip-*/f714613`) · verus-fork `904176caf24f24bfd772c24a61f68aac3ca495ea`
>   (`backend-pluggable-inline-beta`).
>   - **portable-fip 에는 `Fip` 트레이트가 없다.** `Fip` 은 Y4 고유다(`fip/core/src/lib.rs:151`). portable-fip 의
>     타입 수준 장치는 둘이다 — `fip_strict::AllocFreeDrop` 「Types whose drop glue cannot allocate」
>     (`crates/fip-strict/src/lib.rs:278-300`: Verus 아래 `pub use vstd::alloc_check::AllocFreeDrop;`, 평범한 빌드에서는
>     `impl<T: ?Sized> AllocFreeDrop for T {}` 로 아무것도 제한하지 않음) · `DropFreeFn` 「Callables whose drop cannot
>     allocate」(`:302-315`: Verus 아래 `Copy` 그 자체). 사용자 원소 타입은 `#[cfg(verus_keep_ghost)]` 아래
>     `unsafe impl fip_core::AllocFreeDrop for Node {}` 를 써야 하고, 「a crate under `#![forbid(unsafe_code)]` cannot
>     have verified callers with its own element types」(`crates/fip-core/src/lib.rs:56-77`). portable-fip 은
>     `NoDeallocDrop` 를 쓰지 않는다(트리 전체 grep 0).
>   - **verus-fork 의 `vstd::alloc_check` 에 Y4 의 후보 뜻과 맞는 트레이트가 있다.** `pub unsafe trait AllocFreeDrop`
>     「Types whose drop glue performs no allocation」(`source/vstd/alloc_check.rs:7-18`) 위에
>     `pub unsafe trait NoDeallocDrop: AllocFreeDrop` 「Types whose drop glue does not deallocate memory: a
>     `#[verifier::fip]` function (fully in-place, FP²) may drop values of them on paths that return normally」
>     (`:142-153`). 받아들이는 조건 — 「`X` is not a `Box`, its own `Drop` (if any) is `#[verifier::fip]`, and each of
>     its fields has no drop glue or is `NoDeallocDrop`. Every impl in the program is checked, whichever crate it is
>     in.」(`:149-151`; 검사 `source/rust_verify/src/fip_mir.rs:281-283` 「Marker rule」, 컴파일된 MIR 의 drop 위에서 —
>     `:1-7` 「paths that unwind are not covered」). vstd 의 impl 은 원시 타입 · 참조 · `Option`/`Result`/2·3 튜플(원소가
>     `NoDeallocDrop` 일 때) · `Global` · `System` 뿐이고(`:169-251` · `:441` · `:456`) `Box` · `Vec` · `String` 은 없다
>     (`AllocFreeDrop` 은 있다 — `:113-136`). 시험: `no_dealloc_drop_impl_checked`(`Box<u64>` 필드 거절) ·
>     `no_dealloc_drop_impl_needs_fip_drop`(`allocates 0` 인 `Drop` 도 `#[verifier::fip]` 가 아니면 거절) ·
>     `fip_generic_drop_needs_marker`(`T: AllocFreeDrop` 만으로는 fip 함수에서 drop 불가) ·
>     `fip_strict_destructor_must_be_strict`(`#[verifier::fip(strict)]` 에서는 `Drop` 도 strict 여야 함)
>     (`source/rust_verify_test/tests/alloc_check_fip.rs:155` · `:164` · `:173` · `:301`). 같은 계열에
>     `BoundedAllocator` · `FipAllocator` · `FipStrictAllocator`(`:287` · `:428` · `:436`)가 있다.
>   - **뜻:** 이 노트 갈래의 「소유 heap 포인터 없음 / free 하는 Drop 없음」은 verus-fork `NoDeallocDrop` 이 이미
>     기계 검사하는 뜻과 같다 — 최상위 `Box` 거절 · 자기 `Drop` 은 `#[verifier::fip]` · 필드에 재귀. Y4-FIP 등급으로는 F2
>     (해제 0)의 drop 쪽이고, 그 상위 `AllocFreeDrop` 이 F1(할당 0)의 drop 쪽이다. 지금 Y4 의 `Fip` 은 안전한 빈
>     트레이트라 이 뜻을 아무것도 강제하지 않는다.
>   - **남은 결정(형태):** ⓐ `Fip` 을 portable-fip 의 `AllocFreeDrop` 과 같은 꼴로 — Verus 아래 `vstd::alloc_check::
>     NoDeallocDrop` 의 재수출, 평범한 빌드에서는 빈 블랭킷 — 둘지(평범한 빌드에서는 여전히 강제 0, 강제는 Verus
>     `-V alloc-check` 에서만) · ⓑ 이름을 버리고 `NoDeallocDrop` 를 직접 쓸지 · ⓒ 제거할지. ⓐ · ⓑ 의 제약: 사용자 타입의
>     impl 은 `unsafe` 라 `#![forbid(unsafe_code)]` 크레이트에는 쓸 수 없다(portable-fip 과 같은 제약) · `NoDeallocDrop`
>     은 portable-fip 이 아직 쓰지 않으므로 Y4 가 먼저 쓰게 된다.

> **갱신 (2026-11-14, 둘째) — §4-2 결정 · 재수출 결함 측정.** 사용자 결정: 「`NoDeallocDrop`을 직접 쓰도록 하는 게 좋겠어.」(ⓑ).
> - `y4-fip-core` 의 `Fip` 를 지웠다. F2 의 drop 쪽은 `verus!` 안에서 `vstd::alloc_check::NoDeallocDrop` 경로로 직접 쓴다
>   (crate 문서). facade 는 그것을 **재수출하지 않는다.**
> - **측정 — 재수출하면 검사가 꺼진다(fail-open).** 처음에는 portable-fip 의 `AllocFreeDrop` 과 같은 꼴(Verus 아래 재수출 ·
>   평범한 빌드에서 빈 블랭킷)로 두고 Verus 로 탐침했다(scratch — fip-strict · fip-core export 뒤 facade 를 Verus 로 컴파일).
>   facade 를 거친 이름 · vstd 경로 이름 모두, facade 가 로드되면 `Box<u64>` 필드 타입의 `unsafe impl NoDeallocDrop` 이
>   **받아들여지고** `consume<T: NoDeallocDrop>` 의 drop 은 거짓 거부됐다. 재수출이 없으면 같은 탐침이 거부 · 통과다.
>   원인: verus-fork 의 MIR 검사가 마커를 `tcx.def_path_str(*d) == MARKER` 로 찾는다(`source/rust_verify/src/fip_mir.rs:816`;
>   `FipAllocator` · `FipStrictAllocator` 도 `:32` · `:35`) — `def_path_str` 은 보이는 경로를 내므로 공개 재수출이 있으면 문자열이
>   바뀐다(마지막 단계는 추론 — 결과는 측정). vir 쪽(`source/rust_verify/src/query.rs:789` · `source/vir/src/alloc_check.rs:169`
>   등)은 정규 경로라 `AllocFreeDrop` 재수출(portable-fip)은 안전하다. portable-fip `f714613` 은 셋 다 재수출하지 않는다.
> - **게이트:** `just verify-portable-fip` 가 facade 를 Verus 로 컴파일하고 `proofs/verus/fip-probes/no_dealloc_{pos,neg}.rs` 를
>   facade 를 로드한 채 돌린다(받음 / 「this `NoDeallocDrop` impl is not accepted」). 음성 대조: facade 에 재수출 한 줄을
>   넣으면 게이트가 실패한다(측정). `proofs` 게이트 해시 입력에 `fip/core/src/lib.rs` · `Cargo.toml` 을 더했다.
> - **verus-fork 쪽 결함(미수정):** 마커 조회를 정규 경로 비교로 바꾸는 것(예: 크레이트 이름 `vstd` + def path)은 포크의
>   일이다 — 고치기 전에는 Y4 의 어느 크레이트도 그 셋을 재수출하지 않는다.

> **갱신 (2026-11-12) — 툴체인 · Verus · portable-fip 이전.** 사용자 결정: MSRV = `beta-2026-11-05`(rustc
> 1.100.0-beta.10), verus-fork = `backend-pluggable-inline-beta`(`904176c`, `allocates` · `-V alloc-check` ·
> `#[verifier::fip]` 를 가진 포크 `fip` 위), portable-fip = `f714613`.
> - **해소:** riscv64 `prefetch.r` — fip-arch 가 Zicbop `prefetch.r` 을 기본 ISA 인코딩 `ori x0, rs1, 1`(HINT)로 낸다
>   (`3227087`). F1 할당 원천 차이 — portable-fip `fip-prelint` 이 `fip::alloc_source` / `fip::free_source` 선언을
>   받는다(과제 G 구현; `y4-alloc` · seL4 retype 은 아직 선언 안 함 — 첫 `#[fip]` 소비자와 함께 할 일).
> - **새로 생김:** `#[fip(total)]`(strict · 상한 0 · 무 panic 매크로, Verus 빌드에서 `allocates 0` ·
>   `#[verifier::fip(strict)]`(해제 0 · 상수 스택) · `no_unwind` 생성) — facade 의 Y4-FIP 대응표에 행 추가.
>   `fip-prelint --stack`(빌드별 바이트 상한 측정)이 생겼다 — 스택 바이트 상한 항목의 후보, 미채택.
> - **남음:** §4-2 `Fip` 마커 · 꼬리 owned 원소 계약 · F4 고유성. (`fip-prelint` 게이트는 같은 날 추가 — 아래.)
> - **같은 날 해소 — Y4 쪽 할당 원천 선언:** `y4-alloc` · `y4-ipc` · `y4-scudo-sys` 에 `fip::export` 와
>   `fip::alloc_source` / `fip::free_source`(seL4 retype 경계 = `PageBackend` · `Sel4Backend` trait 선언, 풀
>   `alloc`/`free`, scudo FFI). 측정(scratchpad 탐침, `cargo fip-prelint` @ portable-fip `f714613`): export 없음 →
>   y4-alloc 호출 전부 ⊤; export 만 → bump 풀 `alloc` 이 `#[fip]` 통과(거짓 통과), integrated 는 heapless 때문에 ⊤;
>   표식 뒤 → 8 루트 중 6 오류(할당 4 · 해제 1 · `#[fip(1)]` 에 2회 1) · 2 통과(순수 코드 · `#[fip(1)]` 에 1회).
>   scudo FFI 표식은 직접 탐침하지 않았다(`ScudoFfiBackend` 가 원천이라 그 몸체는 열리지 않음). 원천은 불투명하므로
>   할당기 내부의 자체 할당은 세지 않는다(FIP 범위 밖) — 세는 것은 `#[fip]` 함수의 할당기 호출이다.
> - **`fip-prelint` 게이트 추가(사용자 결정 2026-11-12):** `just fip-prelint`(`ci`) — 워크스페이스 위반 0 + 요약
>   = `fip/prelint/workspace.expected`, 탐침을 옮긴 픽스처 `fip/prelint` 판정 = `expected.txt`. 소비자 0 인 동안의
>   공허 게이트 문제는 픽스처로 피한다. 음성 대조: bump 의 `alloc_source` 하나를 지우면 원천 9 → 8 로 실패.

> **갱신 (2026-11-01) — portable-fip 채택.** 사용자 결정: portable-fip(`newsniper-org/portable-fip`, 같은 저자)을
> 외부 의존으로 쓰고(장기적으로 Y4 안으로 흡수, 독립 저장소는 추출판), 비교 노트
> `fip-vs-portable-fip-comparison.md` §8 의 **A · B · C · D 전부** 채택, `y4-fip-*` 는 **얇은 facade**
> (`y4-fip-core` · `y4-fip-arch` — `y4-fip-macros` · arch 크레이트 셋은 없앰), portable-fip 증명은 **Y4 proofs
> 게이트에서 재검증**하되 Verus 백엔드는 **시스템 Z3 4.16.0 고정**.
> - **해소:** §4-3(`T: Default` vs capability — portable-fip 은 호출자의 `hole`) · §4-4(`ArchTuning` — cfg 단일
>   크레이트) · §4-5(`CACHE_LINE` override — `--cfg fip_cache_line`) · §5 Verus ⒜(조합자 기능 명세 — portable-fip
>   증명, Y4 게이트 `just verus-portable-fip` 가 핀한 rev 를 verus-fork 로 재검증 · 변이 대조) · §5 aarch64 `PRFM`
>   (fip-arch) · `#[fip]` 의 실제 검사(할당 원천 · 재귀 · strict 인증서).
> - **남음:** §4-2 `Fip` 마커(facade 에 선언용으로 남김 — `FipBound` 와 뜻이 다름) · 꼬리 owned 원소 계약(두 구현
>   같음) · F1 할당 원천 차이(`y4-alloc` · seL4 retype 은 portable-fip 이 모름 — portable-fip 과제 G) ·
>   `fip-prelint` 게이트(첫 `#[fip]` 소비자와 함께 — 지금 두면 루트 0 인 공허 게이트) · riscv64 `prefetch.r`
>   (no-op) · F4 고유성(어느 쪽도 검사 안 함) · 스택 바이트 상한.

> **갱신 (2026-10-31) — 재점검 · 사용자 결정 · 조치.** 2026-10-31 재점검(4 관점 감사 + 반박 검증, Y4 `1930def`)
> 결과 `fip/core` · `fip/macros` 는 이 노트 이후 바뀌지 않았고 §1 결함은 모두 미결이었다. 사용자 결정:
> **(1)** Y4-FIP 등급(F1 할당 0 · F2 해제 0 · F3 정적 스택 상한 · F4 고유성 · F5 고차 인자 / Y4-FBIP / Y4-FIP(n))
> 채택 — `docs/design_decisions.md` §2.1 · `y4-fip-core` crate 문서. **(5)** bare-metal · MSRV 게이트, `ci`
> 해시 대상 정정, 자동 CI(로컬 pre-push 훅) 모두 둔다. **(6)** AArch64 · RV64GC 는 워크스페이스에 두고, 그
> 테스트는 QEMU(qemu-user)로 저우선순위(nice 19 · idle I/O) 실행.
> - **해소** — `67c1d09`: §1-1(`per_cache_line` 하한 1) · §1-3(`#[fip]` 함수 정의 판정) · §1-4(속성 인자 거부)
>   · §1-5 · §1-6(「Y4-FIP (선언)」 절을 사용자 문서 *뒤에*, 미강제 명시) · §1-7(place 아닌 식 컴파일 오류 —
>   `fip_map!` 도) · §1-8(`fip_map!` 클로저 1회 평가) · §2-1(lints 상속 · `publish = false` · pedantic 정리 ·
>   macros `forbid(unsafe_code)` · x86_64 `deny` + 국소 `allow`) · §2-5(감사 근거 인용 정정) · §3-1(로드맵) ·
>   §3-2(꼬리 · panic 문서) · §3-5(P3 문면 정정) · 테스트 공백(panic · drop 1회 · 상태 전달 · compile_fail ·
>   arch 테스트). `9bec668`: §2-2(bare-metal 3 arch + root task · MSRV · `fip-qemu` · pre-push 훅 `just
>   ci-push`) · `ci` 해시 공백(toolchain · lock · justfile · 지문 포함, `verus-fork/` 제외) · 자동 CI 부재.
>   문서 커밋: §3-3(design_decisions §2.1 정의 · 구현 상태 · 정정, README, CLAUDE.md, `Cargo.toml` 주석) ·
>   §3-4(NOTICE). §4-1 은 결정됨(위 (6)).
> - **번복** — §6 의 「core-only = 컴파일러 강제 zero-alloc 은 과장」 반박은 **번복**한다: core-only 크레이트가
>   다른 크레이트 함수로 전이적으로 할당하는 것과, Y4 할당기 자신이 core-only API 라 크레이트 경계로 F1 을
>   막을 수 없다는 것을 실측했다. 정정은 design_decisions §2.1 · perceus scan §5.1 정정 노트.
> - **아직 결정 대기** — §4-2 `Fip` 마커 형태(`unsafe trait` + F2 의무 / 제거) · §4-3 `T: Default` 와
>   capability 토큰 · §4-4 `ArchTuning` · §4-5 `CACHE_LINE` override · (신규) 꼬리 owned 원소 계약
>   (`compact` 계열의 버린 원소가 살아 있는 채 남음 — capability 토큰이면 부활 위험; `!needs_drop` bound 또는
>   문서 계약).
> - **로드맵 그대로(§5)** — F1 강제는 `#[fip]` 서명/capability 검사로(할당기 handle · untyped cap · 전역 할당자
>   경로가 서명에 없음), Verus ⒜(`compact`/`dedup` 기능 명세 — 첫 소비자보다 먼저) · ⒝. aarch64 `PRFM` ·
>   riscv64 `prefetch.r` no-op. 아래 본문의 「54 verified」는 당시 값(지금 181), precision 행의 「HIU ABI 동결」
>   차단은 2026-10-22 에 풀렸다. 아래 「권장 순서」 5 단계(merge)는 끝났다 — 브랜치는 main 의 조상이다.

- **대상:** `fip/isa-subcrates` @ `468a851`. 별도 detached worktree 에서 점검했다(읽기 전용).
- **범위:** `main...fip` 차이 = 워크스페이스 멤버 `fip/{core,macros,x86_64,aarch64,riscv64}` + `Cargo.lock` 의 경로 패키지 5개.
- **방법:**
  1. 직접 실행: fmt / clippy / test / 교차 타깃 check.
  2. 4차원 리뷰(정확성 · 문서 · 통합 · 로드맵). 각 지적마다 반박 검증자 2명을 붙였다.
     - 지적 61건 중 52건이 살아남았고, 중복을 합쳐 아래로 정리했다.
     - 반박돼 버린 9건은 §6 에 있다.
- 줄 번호는 `468a851` 기준이다.

---

## 0. 실측 요약

| 검사 | 결과 |
|---|---|
| `cargo fmt --all -- --check` | ✅ **해소 (2026-10-02, `8ed1f70`)** — 당시: ❌ **실패** — `fip/x86_64/src/lib.rs:47-53`. 이 커밋(a1799cd, 2026-09-04)이 쓰인 뒤 rustfmt 가 1.9.0(rustc 1.98.1)으로 올라가면서 한 줄 포맷을 요구한다. main 은 통과. ⇒ **이 브랜치에서 `just ci` 는 빨간불** |
| `cargo clippy … --all-targets -D warnings` (fip 5개) | ✅ — 단 workspace lints 를 받지 않은 상태라서다(§2-1) |
| `cargo test` | ✅ core 10 unit + 5 doctest, macros 1 doctest. arch 크레이트 3개는 **테스트 0** |
| `cargo check --target` | ✅ x86_64-unknown-none (core·x86_64), aarch64-linux-gnu, riscv64gc-linux-gnu. bare-metal aarch64/riscv64 타깃은 미설치 |
| MSRV 1.94.0 | ✅ 빌드·테스트 통과(검증 에이전트 실측) |
| main 대비 | `HEAD..main` 비어 있음(main 을 이미 두 번 merge). 충돌 없음. 단 main 작업 트리의 미커밋 정정(glossary 등)이 커밋되면 다시 merge 해야 한다 |

---

## 1. 결함 (고쳐야 함)

1. **`per_cache_line::<T>()` 가 `size_of::<T>() > 64` 이면 0 을 돌려준다.**
   - 위치: `fip/{x86_64,aarch64,riscv64}/src/lib.rs` 의 `checked_div` match (x86_64 :35-40, 나머지 :31-36).
   - 「batch 크기」로 쓰면 `chunks(0)` 은 panic 하고, stride 루프는 멈추지 않는다.
   - 지금 호출자가 없어 잠재 결함이다.
   - → `Some(0) => 1` 로 하한을 걸고, ZST/1/64/65/128 B 단위 테스트를 단다.
2. ✅ **해소 (2026-10-02, `8ed1f70` — `asm!("prefetcht0")`, x86_64-unknown-none release asm 에서 인라인 확인).** 당시: **x86_64 `prefetch_read` 가 커널 타깃(`x86_64-unknown-none`)에서 인라인되지 않는다.**
   - `_mm_prefetch` 는 `#[target_feature(enable="sse")]` 인데 해당 타깃은 SSE 를 끈다.
   - 그래서 힌트마다 out-of-line `call`/`jmp` 가 된다(asm 실측). host 에서는 `prefetcht0` 로 인라인된다.
   - SAFETY 주석이 실제 의무(SSE)가 아니라 포인터를 근거로 든다(`:47-48`).
   - 문서(`:42-43`)는 「PREFETCHT0」로 인라인된다고 말한다.
   - → `core::arch::asm!("prefetcht0 [{0}]", in(reg) p, options(nostack, preserves_flags, readonly))` 로 바꾸고, SAFETY 를 고치고, `x86_64-unknown-none` 빌드 게이트를 둔다.
3. **`#[fip]` 의 함수 판정이 느슨하다.**
   - 최상위 토큰 어딘가에 `fn` Ident 가 있으면 통과한다(`fip/macros/src/lib.rs:48-51`).
   - 그래서 `type F = fn();` · `const C: fn() = …` · `static` · `impl Tr for fn()` 도 받는다.
   - → 속성·가시성·한정자(const/async/unsafe/extern) 다음 위치에 `fn` 이 있는지 검사하고, compile_fail doctest 를 단다.
4. **`#[fip]` 가 속성 인자를 조용히 버린다.**
   - `_attr` 를 읽지 않는다(`:46`). 로드맵 옵션이 생기면 전방 호환이 위험해진다.
   - → `_attr` 가 비어 있지 않으면 `compile_error!` 를 낸다.
5. **`#[fip]` 의 주입 문서가 확인되지 않은 사실을 단정한다.**
   - 「힙 할당 없음(no-alloc)」을 사실처럼 적는다(`:61-62`). 할당하는 함수, `async fn`, 재귀 함수에도 붙는다.
   - → 「declared FIP — v1 에서 미강제」로 문면을 고친다.
6. **`#[fip]` 의 문서 주입이 앞에 붙어 원래 rustdoc 요약 줄을 가로챈다.**
   - `let mut out = doc; out.extend(item);` (`:66`). 내부 경로(`design_decisions §2.1`)가 하류 문서로 샌다.
   - → 사용자 문서 뒤에 `# FIP` 절로 붙인다.
7. **`fip_update!` 에 place 가 아닌 식을 넣어도 컴파일되고, 아무 일도 하지 않는다.**
   - 원인: `&mut $place` (`fip/core/src/lib.rs:149`). 예: `const K` · `x.clone()` · `f()`.
   - 경고도 없다. 외부 크레이트 매크로 안에서는 `const_item_mutation` lint 가 억제되기 때문이다.
   - → `fn fip_update<T>(&mut T, impl FnOnce(T)->T)` 함수형으로 가거나, compile_fail 테스트를 단다.
8. **`fip_map!` 이 원소마다 클로저 식을 다시 평가한다.**
   - 위치: `:169`. `move` 클로저의 상태가 원소 사이에서 이어지지 않는다(`[11,11,11]` ≠ 기대 `[11,12,13]`).
   - 문서의 `FnMut` 의미(`:156-157`)와 어긋난다.
   - → 루프 전에 한 번 바인딩하거나, 제네릭 함수로 바꾼다.

## 2. 통합 · CI 공백

1. **fip 크레이트 5개 모두 `[lints] workspace = true` 와 `publish = false` 가 없다.**
   - 기존 멤버는 모두 선언한다(`alloc/Cargo.toml:12,30` 등).
   - 그래서 workspace 정책(clippy all=deny · pedantic · missing_docs · unsafe_op_in_unsafe_fn)이 빠졌다.
   - 켜면 pedantic 경고 약 20건이 `-D warnings` 에 걸린다. 종류: `doc_markdown`, `inline_always`, `missing_panics_doc`, `items_after_statements`.
   - → 켜고 고친다. `y4-fip-macros` 에는 `#![forbid(unsafe_code)]` 를 추가한다.
2. **CI 가 host 에서만 돈다.**
   - `just build/test/lint` 은 host `--workspace` 만 돈다(`justfile:80-97`). bare-metal·교차 타깃 빌드가 없어서 위 §1-2 가 숨어 있었다.
   - `rust-toolchain.toml` 에 `targets` 가 없다. aarch64-unknown-none, riscv64gc-unknown-none-elf 는 미설치다.
   - → `just fip-cross` 게이트를 `ci` 에 넣는다. MSRV(1.94.0) job 도 고려한다.
3. **arch 선택 장치가 없다.**
   - 어느 `y4-fip-<arch>` 든 아무 타깃에서나 오류 없이 빌드된다. `target_arch` 가드도, facade 크레이트도 없다.
   - `#[fip]` 는 core 나 arch 크레이트로 재수출되지 않는다.
   - 매니페스트 설명 「FIP macros — … specialization」은 실제 내용(arch 튜닝 상수뿐)과 다르다.
4. **소비자가 0이다.**
   - `alloc`/`ipc`/`capsules`/`kernel` 어디도 fip 에 의존하지 않는다. `Fip` 트레이트 구현체도 0이다.
   - 설계가 지목한 hot path(IPC fast path · 스케줄러 · alloc 메타데이터 · capsule 상태 기계)에는 아직 연결되지 않았다.
   - → 첫 소비자(예: `alloc/src/slab.rs` freelist compaction)를 고르거나, 「소비자 없는 라이브러리」라고 명시한다.
5. **unsafe-audit gate 는 문서상 근거만 있다.**
   - x86_64 크레이트(`:13`)가 「capsule §2.1 unsafe-audit gate」를 근거로 들지만, 그 게이트를 실행하는 도구나 레시피가 없다.
   - → 게이트를 구현하거나 문면을 고친다. `#![deny(unsafe_code)]` + 해당 fn 에만 `#[allow]` 를 쓴다.

## 3. 낡은 문서

1. **`y4-fip-core` crate 문서의 로드맵이 낡았다**(`fip/core/src/lib.rs:34-40`, `:48`).
   - `#[fip]` proc-macro(ffb83cb)와 per-ISA arch 모듈(a1799cd)이 이미 착지했는데도 「다음 단계」로 남아 있다.
   - 「제공 API」 목록(`:26-32`)에 `#[fip]` 이 없다.
2. **combinator 문서가 부정확하다.**
   - `compact`/`compact_with`/`dedup` 은 반환 길이 뒤의 원소가 「제자리 유지」라고 하지만, 실제로는 swap 으로 순서가 섞인다. 버린 원소는 drop 되지 않는다.
   - `fip_update!` 는 panic 시 `Default` placeholder 가 남는 점을 적지 않았다.
   - macros 문서의 「런타임 TCB 아님」은 「빌드 TCB 에는 듦(P7)」으로 보강해야 한다.
3. **프로젝트 문서가 `fip/` 를 모른다.**
   - `CLAUDE.md` §5 레이아웃 · §2 상태에 없다.
   - `README.md` 에도 없다: `:92`(workspace 멤버 목록), 트리, 상태표, 테스트 목록.
   - `docs/phase_plan.md` 에 위치 없음.
   - `docs/design_decisions.md` §2.1 과 perceus scan §9 는 아직 「설계만」 상태이고, 구현이 §5.1 설계와 다른 점을 기록하지 않았다(강제 0, reuse 미통합, inline-macro → 함수 + macro_rules).
4. **NOTICE Acknowledgements 에 아이디어 출처가 빠졌다.**
   - 빠진 것: Perceus(PLDI'21), Frame-Limited Reuse(ICFP'22), FP²(ICFP'23), Koka `fip fun`. crate 문서는 이들을 인용한다.
   - 코드 import 는 0건이다.
5. **P3 「계약은 core 가 공유」 문면에 실체가 없다.**
   - arch 크레이트 3개가 그렇게 적지만(`:10-11`), core 에는 arch 계약(trait/const)이 없다. ARCH/CACHE_LINE/per_cache_line/prefetch_read 는 복붙이다.
   - `docs/hw_mechanism_abstraction.md` registry 행도 없다.

## 4. 결정 필요 (사용자)

1. ~~**aarch64/riscv64 크레이트를 지금 워크스페이스에 둘지.**~~ — **닫힘**: 둔다(2026-10-31 (6) · 2026-11-14 재확인 · D2 예외 기록 — 위 2026-11-14 갱신).
   - D2(x86_64 first)와 `hw_mechanism_abstraction.md` §5 3단계(「타 arch backend 는 그 form-factor 착수 시」)와 긴장한다.
   - 갈래: 명시적 예외로 승인해 D2/CLAUDE.md §8 에 기록 / form-factor 착수까지 워크스페이스에서 뺌.
2. ~~**`Fip` 마커 트레이트의 뜻.**~~ — **닫힘**(2026-11-14): `Fip` 삭제 · verus-fork `vstd::alloc_check::NoDeallocDrop` 를 직접 씀(ⓑ) — 위 2026-11-14 갱신 「§4-2 결정」.
   - 지금은 구현체·bound·`#[fip]` 연동 모두 0이고, 안전 트레이트라 의무도 없다.
   - 갈래: 「소유 heap 포인터 없음 / free 하는 Drop 없음」 같은 뜻을 정해 `unsafe trait` + derive 로 / 정의될 때까지 제거.
3. **capability 타입과 `T: Default` 요구의 충돌.**
   - `fip_update!`/`fip_map!` 은 `mem::take` 를 쓰므로 `Default` 가 필요하다. capability 토큰에 `Default` 를 주면 placeholder 토큰을 mint 하게 되어 C2/P11 을 위반한다.
   - 갈래: placeholder 없는 변형(panic=abort 전제의 replace_with) / `fip_update_with!(place, placeholder, f)`.
4. **arch 계약 형태.** core 에 `ArchTuning` trait(또는 const 계약)을 두고 facade 를 둘지, 지금의 복붙 구조를 유지할지.
5. **`CACHE_LINE` override.** 문서는 「플랫폼별 override 대상」(Apple M / Cavium = 128 B)이라고 하지만 장치가 없다. cfg/feature 로 할지.

## 5. 로드맵 (차단 원인 포함)

| 항목 | 상태 | 실제 차단 원인 |
|---|---|---|
| `#[fip]` no-alloc guard (debug) | 미착수 | y4-alloc 이 `GlobalAlloc` 이 아니다(`alloc/src/integrated.rs:16-19`). 루트 태스크가 y4-alloc 을 링크하지 않는다(`kernel/Cargo.toml` deps 비어 있음). per-CPU 상태도 없다. 사슬: GlobalAlloc 어댑터 → kernel 링크 → per-CPU CPU-id → guard. 대안으로 컴파일 타임 장치(`#[fip]` 크레이트의 `alloc` 금지 lint/그래프 검사)도 있다 |
| Verus 「할당 0 + 스택 bounded」 | 미착수 | verus-fork 하네스는 이미 돈다(54 verified). 진짜 공백은 **명세 인코딩**이다. 둘로 쪼갠다. ⒜ `compact`/`dedup` 기능 명세는 지금 쓸 수 있다(`proofs/verus/src/fip/`, formal-first). ⒝ zero-alloc/스택 상한 인코딩 설계만 verus-fork 안정화에 건다. 소비자가 ipc/alloc 에 들어오기 전에 ⒜ 가 선행되어야 한다 |
| aarch64 `PRFM PLDL1KEEP` / riscv64 `prefetch.r` | no-op stub | 기술적 차단은 없다. PRFM 은 ARMv8-A 기본이고, `prefetch.r` 은 ORI HINT 공간이라 Zicbop 없는 코어에서는 no-op 이다. 막는 것은 §4-1 결정과 `forbid(unsafe_code)` 완화(audited allow) 정책이다 |
| allocator drop-then-reuse fast path (perceus scan §3) | 미착수 | AllocFrontend/Freelist trait 미착지. 지금 SLAB zone 이 이미 LIFO(`alloc/src/slab.rs:66-73`)라 즉시 재사용과 hardened quarantine(B2/B6)·zero-on-free 와의 정합을 먼저 설계해야 한다. bench 측정 게이트도 정의해야 한다 |
| precision(free-at-last-use) → 민감 자료 early-drop + zeroize (design_decisions §2.1) | 담당 없음 | key-mgmt 구현, HIU ABI 동결(임대별 키 `0xE80`). lint 냐 타입(`Zeroizing<T>`)이냐를 먼저 정한다 |
| FP² 「상수 스택」 절반 | 계획 없음 | `#[fip]` 가 재귀 함수를 받는다. 위 Verus ⒝ 와 함께 다룬다 |

## 6. 반박되어 버린 지적 (참고)

검증자 다수가 반박한 것. 재검토가 필요하면 근거는 워크플로 저널 `wf_3ee45741-4f5` 에 있다.
- 「core-only 경계 = 컴파일러 강제 zero-alloc」 주장이 과장이라는 지적(3건 변형)
- `fip_update!`/`fip_map!` panic 시 placeholder 잔류(문서 보강 항목 §3-2 로만 남김)
- crate 문서가 reuse fast path / global allocator hook 을 「있는 것처럼」 쓴다는 지적
- unsafe-audit gate 의 lint 미구현(§2-5 로 흡수)
- FIP Verus 산출물이 deferred 목록에 없다는 지적, FP² 상수 스택 무계획(§5 표로 흡수)
- CACHE_LINE 64 B 가 destructive-interference 크기를 과소평가(§4-5 로 흡수)

---

## 권장 순서 (merge 전 최소)

1. fmt 정정(§0) — `just ci` 녹색 복구.
2. `[lints] workspace = true` + `publish = false` + pedantic 정리(§2-1).
3. §1-1(`per_cache_line` 하한) · §1-2(prefetch `asm!`) · §1-3~6(`#[fip]` 판정·인자·문서) · §1-7~8(매크로) + 테스트.
4. §3 문서 정리(crate 로드맵, CLAUDE.md/README 등재, NOTICE, design_decisions §2.1 realization 상태).
5. 그다음 main 의 미커밋 정정 커밋 → main → fip merge → fast-forward 검토.

§4 결정과 §5 로드맵은 merge 를 막지 않는다. 다만 첫 소비자를 넣기 전에 §4-2 · §4-3 · §5 Verus ⒜ 가 선행되어야 한다.
