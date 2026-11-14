---
name: Y4 build & dev 결정 (D1–D4)
description: D1 build system, D2 1차 타겟 arch, D3 외부 의존 통합 방식, D4 Phase B 구현 순서. 사용자가 2026-05-04 에 확정.
type: project
originSessionId: 78ff80c3-5421-425a-9e23-3da166ef2bb9
---
Phase B 진입 직전 (2026-05-04) 사용자가 비교분석 후 직접 확정한 4 개 결정.

**D1 — Build 시스템:** Cargo workspace + justfile, justfile 은
logicutils 도구(`freshcheck` / `stamp` / `lu-par` / `lu-rule` /
`lu-deps`)로 incremental + DAG 빌드 orchestration.  (2026-10-01 정정:
logicutils 는 이제 adsmt 안에 absorbed — 도구는 `logicutils-testing` 패키지(adsmt PKGBUILD 의 split package, `adsmt-meta-testing` 이 끌어옴)로
설치. `/home/ybi/logicutils/` 는 2026-05-07 에 멈춘 standalone.)
**Why:** Rust-only IDE/cargo 통합 + logicutils 의 hash-driven freshness 가
seL4/Limine 같은 외부 build 와도 잘 정합. Bazel 의 학습 곡선/단일 진실원
부담 회피.
**How to apply:** 새 서브트리는 자체 `justfile` 가질 수 있음. top-level
justfile 이 sub-justfile 호출. logicutils 사용법은 `man <tool>`
(logicutils-testing 이 /usr/share/man/man1 에 설치) → adsmt 클론
`/home/ybi/AD1/state/logicutils-frozen/docs/man/` (또는 frozen standalone
`/home/ybi/logicutils/docs/man/*.1`) 참조.  주의: `just` 는 파일의 **첫
레시피**를 기본으로 돈다 — [[just_first_recipe_trap]].

**D2 — 1차 타겟 아키텍처:** **x86_64 only** (Phase B). aarch64 등 다른
arch 는 해당 형상(핸드헬드/SoC) 작업 시작 시 추가.
**Why:** seL4 + Limine + QEMU 가 x86_64 에서 가장 성숙. 첫 부팅 검증
속도 최대.  (2026-10-02 정정: AXAU25 는 legacy 참조 구현의 Stage-0 보드로 WaveTensor
비정본 메모에서 폐기 표시. 정본은 보드를 지정하지 않고 실리콘·FPGA 실물 실측도
0건이다. 메모상 2026-07-12 AMD→Lattice 이주 결정이 있으나 후속 메모는
UltraScale+ 를 성능 fabric 으로 유지 — 보드는 미정.)
**How to apply:** 모든 빌드 타겟/CI matrix 가 x86_64 only. cross-arch
generic abstraction 은 미리 만들지 말 것 — Phase B 후반 형상 분기 시 그때
도입.  **명시적 예외 (사용자 결정 2026-10-31, 2026-11-14 재확인):** Y4-FIP arch
튜닝 `fip/arch`(x86_64 · AArch64 · RV64, cfg 선택)는 세 arch 모두 워크스페이스에
두고 `bare-metal` · `fip-qemu` 게이트로 지킨다 — CLAUDE.md §8 ·
`hw_mechanism_abstraction.md` §5 3단계에 기록.

**D3 — 외부 의존 통합:** **hybrid** — non-Rust upstream (seL4, Limine,
필요 시 NetBSD rump) 은 `git submodule` 로 `third_party/`. Tock 의 Rust
crate 들은 cargo `[patch.crates-io]` + git deps 로 워크스페이스에 직접
패치.  (2026-10-02 실측: 이는 정책이고 아직 적용 사례 0 — 루트 Cargo.toml 에
`[patch.crates-io]` · git dep 없음, Tock crate 미도입.)
**Why:** 두 ecosystem 의 자연스러운 메커니즘을 그대로 사용. Rust 측은
cargo 의 dependency resolver 가 일관성 보장, 비-Rust 측은 submodule 의
upstream rebase 가 쉬움.
**How to apply:** 새 외부 의존 추가 시 — Rust crate 면 `[patch.crates-io]`
또는 git dep, 그 외엔 submodule. 두 메커니즘을 한 의존에 동시 적용 금지
(혼란 방지).

**D4 — Phase B 구현 순서:** `proofs/` 빌드 하네스 → `boot/` (Limine→seL4
QEMU) → `ipc/` & `alloc/` 병렬 → `capsules/` (non-HIU) → 그 다음.
**Why:** formal-first 원칙상 proofs 하네스가 모든 후속 PR 의 전제. boot
는 신규 privileged path 가 0 (binary 합치기) 이라 proofs 직후 자연.
ipc/alloc 은 서로 독립이라 병렬 가능. capsules 는 ipc 위에 얹힘.
**How to apply:** PR 머지 순서를 본 순서로 강제. 한 단계 끝나기 전에
다음 단계의 코드 PR 을 만들지 말 것 (명세 PR 은 가능). HIU/lease 런타임은
`docs/hiu_abi.md` 가 v1.0 frozen 될 때까지 차단.

## Phase B step 2 (boot) 추가 결정 (2026-05-04)

**seL4 버전 핀:** 당시 **15.x stable** → 현재 submodule **16.0.0**
(2026-08-30 bump, commit `d30c897`, `third_party/sel4` 6e7c3b7).
**Limine 버전 핀:** 당시 **12.x stable** → v12.6.1 → 현재 **v12.9.4** (2026-10-23 갱신 — 12.x 안의 버그 수정 · 라이선스 정리; 12.9.2 부터 `3RDPARTY.md` 가 바이너리와 함께 가야 해서 boot ISO 가 `COPYING` · `3RDPARTY.md` 를 싣는다)
(v12.6.1 은 같은 commit `d30c897`, `third_party/limine` 4e9e0d9; v12.9.4 는 `third_party/limine` 8ad14430).
**CMake invocation wrapping:** **logicutils-only**. xtask / cargo-make /
CMakePresets / cmake -P / rust-script 모두 제외.
**Why:** D1 결정("Cargo workspace + justfile + logicutils") 과의 정합성
최우선. 추가 도구 stack 0. 형상별 `-D` flag matrix 는 `boot/<sub>.rules`
(`lu-rule` consumable) + `lu-par` 가 표현. freshness 는 `freshcheck`/
`stamp` (이미 ci 게이트에서 검증된 패턴).
**How to apply:** boot/ 의 cmake 호출은 `lu-rule --rulefile=boot/<sub>.rules --dry-run <target> | bash`
형태(실물: `boot/justfile:40`)로만 — `--dry-run` 출력을 조건 평가로 오독하지 말 것 ([[just_first_recipe_trap]]). justfile recipe 는 그 한 줄과 logicutils 산출물 후처리만.
형상 matrix 가 늘면 룰 파일 행을 늘리지, justfile recipe 를 늘리지 말 것.
표현력 한계가 실측되면(예: 5+ 형상 × 2 build mode) 그때 재평가.

**verus-fork pin (2026-11-12, user decision):** branch `backend-pluggable-inline-beta` `904176caf` — the backend-pluggable code carried onto the fork's `fip` branch (upstream `release/0.2026.11.02.8bf68ee` + `allocates` / `-V alloc-check` / `#[verifier::fip]`; contains portable-fip's Verus pin `c716c2b`). Toolchain `beta-2026-11-05` (rustc 1.100.0-beta.10), Z3 system 4.16.0; binary reports `0.2026.11.12.904176c`. Y4 proofs verified unchanged (181). `.gitmodules` branch updated. The gate fingerprint now includes the fork commit + `verus --version` + Z3, so a fork-only bump re-runs the proofs gate.
**verus-fork pin (2026-10-31, superseded):** submodule `verus-fork` = `backend-pluggable` `559ac52db` — rebased onto upstream tag `release/0.2026.10.18.7d82994` (old pin `c9b9a45ee` kept on `origin/backend-pluggable-pre-rebase-0.2026.10.18`). Toolchain rustc 1.99.1 (fork `rust-toolchain.toml`); Z3 = system 4.16.0 via `verus-fork/source/z3 → /usr/bin/z3` symlink (gitignored; the fork's `get-z3.sh` also pins 4.16.0). Rebuild from clean caches: `cd verus-fork/source && bash -c 'source ../tools/activate && vargo build --release'`. Upstream #2486 made `Set`/`Map` finite (`Set::new` → `Option<Set>`, `Map::new(Set, fv)`; infinite = `ISet`/`IMap`) — Y4 proofs adapted in 3 places.
