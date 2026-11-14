<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- SPDX-FileCopyrightText: 2026 윤병익 (BYUNG-IK YEUN) and Y4 contributors -->

# Y4 — Project Context for Claude Code

## 1. What Y4 is

**Y4** is a Type-1 Rust hypervisor that serves as the common base OS layer
for every commercial form factor that hosts a WaveTensor accelerator
(server-farm host, special-purpose laptop, rack-mount node, handheld+dock,
embedded SoC/SoM).

Y4 is a sibling project to **WaveTensor** (`/home/ybi/WaveTensor/`).
WaveTensor is the accelerator (canonical architecture guide + clean-room
RTL reimplementation in SpinalHDL/SystemVerilog + assembler + cocotb/formal
tests); Y4 is the host hypervisor that exposes the accelerator's hardware
capabilities (HIU configuration surface: per-partition address translation,
tenant lease, physical-address masking keys, page ownership) as OS-level
capabilities. Terms: `docs/glossary.md`.

The original Y4 design memo was drafted inside the WaveTensor repo as
`WaveTensor/.claude-memos/host_a_custom_hypervisor.md`. **The canonical
design document now lives here at `docs/architecture.md`.** When Y4
design changes, update Y4's copy first; only mirror to WaveTensor's memo
if a change crosses into WaveTensor's RTL ABI.

## 2. Status

**Phase B complete.** Y4 가 WaveTensor RTL 의 실제 운용 전에 먼저
개발된다 — 운용 데이터 대신 **HIU ABI 명세**(`docs/hiu_abi.md`)가
capability 스키마의 입력. 모든 하드웨어 의존 코드는 mock 뒤로 격리.

5개 Phase B 단계 모두 그린:
1. `proofs/` Verus + Rocq + Isabelle 하네스 (212 verified, 0 errors — 스냅샷; `just verus` 권위)
2. `boot/` Limine v12.9.4 + seL4 16.0.0 → QEMU `qemu-smoke` PASS
3. `ipc/` (18 tests) + `alloc/` (22 tests, +2 with `--features scudo`)
   Rust 크레이트 + Verus refinement proof
4. `capsules/` PCIe enum 드라이버 (16 tests)
5. `kernel/` root task — 시리얼에 **`Hello, Y4`** 출력
   (`qemu-smoke` PASS)

**HIU/lease 런타임 차단 해제 (2026-10-22)**: `docs/hiu_abi.md` 가 `v1.0 frozen`
(Y4 + WaveTensor 양측 sign-off — 정본 동결 sha `b16fc07`, Y4 동결 내용 `783b119`)이고,
`HIU_ABI_VERSION` 레지스터(`0xFFC`)의 비0 판 값은 양측 합의(정본 §3.10)로 고정돼 있다. 판 분할은
`(major << 16) | minor`, v1.0 = `0x0001_0000` 이다(Y4 제안 · WaveTensor 동의
2026-10-05, 정본 spec 커밋 `6a25359` 에 착지). 비0 판 값은 양측 sign-off 뒤에만 장치에 들어가고,
그 커밋은 `0xF0C` FP_SHAPE 배선과 함께이거나 그 뒤다(`docs/hiu_abi.md` §0). 판 값 커밋 W8 `40de875`
(2026-10-26)로 장치는 `0xFFC` = `0x0001_0000` · `0xF0C` = `0x0100_400A` 를 내고, Y4 가 2026-10-27 에 RTL diff 와
장치 값을 대조했다(판 0 은 여전히 레이아웃을 약속하지 않는다 — `docs/glossary.md` §10). 그래서 `hiu/` mock-HIU 와
lease 런타임(Phase C)은 착수할 수 있고, *실장치* 결속은 Y4 쪽의 플랫폼 레지스트리 항목 · `hiu/` 를
기다린다(판 워드 Verus 명세는 2026-11-14 착지 — `proofs/verus/src/lease/version.rs`).

전체 Phase A → Phase E 진행은 `docs/phase_plan.md` 참조.

## 3. License

**Single-license Apache-2.0** for everything Y4 itself writes.

This is intentionally simpler than WaveTensor's multi-license layout
(SHL-2.1 / CERN-OHL-W-2.0 for HW, LGPL-2.1+ / BSD-2 / Apache-2 for SW,
CC-BY-4.0 for docs). Y4 is single-license because:

- Patent grant matters (Apache-2.0 §3).
- Compatible with every base Y4 reuses (seL4 BSD-2, Tock MIT/Apache-2,
  DragonFlyBSD BSD-3, Redox MIT, Limine BSD-2).
- Permissive enough for guest workloads (users layer their own distro
  on top with whatever proprietary apps they want).

**SPDX header policy** (every source file Y4 ships):

```rust
// SPDX-License-Identifier: Apache-2.0
// SPDX-FileCopyrightText: 2026 윤병익 (BYUNG-IK YEUN) and Y4 contributors
```

Documentation:
```markdown
<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- SPDX-FileCopyrightText: 2026 윤병익 (BYUNG-IK YEUN) and Y4 contributors -->
```

For ported code, **preserve the upstream SPDX line** and add Y4's line
below it. See `CONTRIBUTING.md` §3 for full rules.

GPL'd Linux drivers, when ported as 3rd-tier-fallback capsules, stay
**GPLv2 in their own capsule binary** with no direct linkage from the
Y4 main tree. See `docs/licensing.md` §2.

## 4. Reuse manifest

| Layer | Origin | License | Reuse mode |
|-------|--------|---------|-----------|
| Microkernel | seL4 | BSD-2-Clause | Binary as-is (formally verified) |
| Driver isolation | Tock | MIT/Apache-2 | Capsule pattern + crate reuse |
| IPC | DragonFlyBSD LWKT + Redox scheme | BSD-3 / MIT | Source port (fused) |
| Allocator | DragonFlyBSD lock-free SLAB + LLVM scudo | BSD-3 + Apache-2.0 | Algorithmic fusion (replaces original SLUB+OpenBSD-malloc plan; see `docs/architecture.md` §Memory allocator) |
| Bootloader | Limine (1st), GRUB2-BLS (2nd), U-Boot (3rd), coreboot (4th) | mixed | Chain-loaded only, never linked |
| Verification | Verus, Coq, Kani | MIT / LGPL-2.1 / Apache-2/MIT | Build-time only |
| FIP (Y4-FIP in-place blocks) | portable-fip (same author) | MIT OR Apache-2.0 (taken as Apache-2.0) | cargo git dep pinned by rev, re-exported by `fip/{core,arch}`; long-term moved into Y4 |

**Excluded from Y4:** `systemd-boot` (boot-entry tool chain is
systemd-tied; misaligned with Y4's BSD/Redox/Tock+Rust ecosystem),
`rEFInd` (no transactional-update hooks). See `docs/architecture.md`
§Bootloader for the full priority table and rationale.

## 5. Repository layout

```
Y4/
├── LICENSE              Apache-2.0 (full text)
├── NOTICE               attributions + reuse manifest
├── README.md            project overview (longer + per-subsystem status)
├── CONTRIBUTING.md      DCO sign-off + SPDX header rules
├── CLAUDE.md            this file (Claude Code project context)
├── Cargo.toml           workspace root
├── rust-toolchain.toml  channel = beta-2026-11-05 (MSRV = rustc 1.100.0-beta.10, `rust-version = "1.100"`)
├── justfile             top-level recipes (ci / scudo-fetch / mirror-memory / ...)
├── docs/
│   ├── architecture.md     canonical design memo
│   ├── glossary.md         WaveTensor terms (HIU/lease/masking/...) from the canonical guide
│   ├── hiu_abi.md          Y4 ↔ HIU ABI (가속기-대면; **v1.0 frozen** 2026-10-22 — 양측 sign-off, 정본 부록 E + §3.10 v1.0 묶음 · WaveTensor 동결 sha `b16fc07` · Y4 동결 내용 `783b119` — `hiu/` unblock, 판 값 커밋 `40de875` 대조 완료)
│   ├── y4_abi.md           게스트↔하이퍼바이저 ABI (Y4 ABI) v0 draft (게스트-대면)
│   ├── lease_capability.md lease capability schema v0.9
│   ├── licensing.md        Apache-2.0 main + GPL-capsule isolation
│   └── phase_plan.md       Phase A → Phase E progression + entry triggers
├── alloc/               y4-alloc (DragonFly SLAB + hardened backend)
├── capsules/            y4-capsules (Tock isolation + PCIe enum)
├── fip/{core,arch}/     y4-fip-core / y4-fip-arch — Y4-FIP(Fully in-Place, Perceus/FP²
│                        차용) 정의(F1–F5 · FBIP · FIP(n), 2026-10-31) + portable-fip
│                        facade(2026-11-01): Verus 증명된 in-place 조합자(hole 자리값) ·
│                        strict 인증서 · `#[fip]`/`#[fbip]`(실제 검사) · cfg 선택 arch 튜닝
│                        (소비자 없음; 미결: `.claude-notes/fip-isa-subcrates-open-items.md`)
│                        `fip/prelint/` = `just fip-prelint` 게이트 픽스처(워크스페이스 밖)
├── ipc/                 y4-ipc (Redox scheme + LWKT msgport hybrid)
├── kernel/              y4-roottask (bare-metal x86_64-unknown-none)
├── scudo-sys/           y4-scudo-sys (LLVM scudo C++ FFI)
├── boot/                Limine config + seL4 cmake rules + ISO assembly
├── proofs/{verus,coq,isabelle}/
│                        Verus + Rocq + Isabelle/HOL specifications.
│                        - verus/ + coq/ = Y4 측 작성 spec (1st-tier
│                          + reserved 2nd-tier)
│                        - isabelle/ = adsmt-emit-isabelle 의 자동 emit
│                          산출물 위치 (R7.7, 2026-06-03 — adsmt 는
│                          2026-11-01 부터 Y4 일정에서 분리, emit 정지) — seL4 팀 측
│                          L4.verified inbound contract entry (`verus_to_
│                          isabelle.md` §1.7), `imports Main` 만 의존
├── tools/{git-hooks,scudo-fetch.sh}
├── .claude-memories/    read-only mirror of Claude Code's project memory
├── .claude-notes/       design memos + decision archives (git-tracked)
│   ├── trackers/        active ledgers / trackers (CVE, paper venues, threats)
│   └── _completed/      completed work archive
├── third_party/
│   ├── sel4/            git submodule (seL4 16.0.0)
│   ├── limine/          git submodule (Limine v12.9.4)
│   └── scudo/           pinned standalone (PIN.toml + materialised on demand)
└── verus-fork/         git submodule — newsniper-org/verus, branch
                         `backend-pluggable-inline-beta` (2026-11-12 —
                         backend-pluggable 을 포크 `fip` 위로 옮긴 것:
                         `allocates` · `-V alloc-check` · `#[verifier::fip]`,
                         upstream 0.2026.11.02, rustc beta-2026-11-05;
                         이전 `backend-pluggable` = PR-Verus-Backend land 위치,
                         R3.11+R3.12+R7.3 scope 확장).  Y4 가 system verus
                         호출 X — submodule path 의 `source/target-verus/
                         release/verus` binary 호출 (proofs/verus/justfile).
                         **R7.3 scope (2026-06-03)**: `-V adsmt` (verify)
                         + `-V emit-isabelle` / `-V emit-rocq` (자동 emit)
                         + AOT prelude bank + JIT trace load 모두 직접
                         wire — Y4 측 wrapper Rust 코드 0 (sibling repo
                         `y4-verus2{isabelle,rocq}` 폐기, P-redesign.4/.5
                         superseded by R7.1).  **adsmt 분리 (2026-11-01)**:
                         adsmt 는 위임 백엔드 대규모 리팩터링 중이라 Y4 일정 ·
                         게이트에서 분리 — Y4 의 Verus 백엔드는 시스템 Z3
                         4.16.0 고정, logicutils 는 계속 사용
```

`hiu/` is the one Phase B subsystem still missing — unblocked since
`docs/hiu_abi.md` became v1.0 frozen (2026-10-22); not started yet.

## 6. Engineering principles

These are non-negotiable; they govern every Y4 decision:

1. **TCB minimization.** Tenant data must not traverse a Linux stack.
   Every layer above the seL4 base must justify its inclusion in the
   trust boundary.
2. **Capability-based isolation.** Lease, MMIO access, memory regions
   — every cross-tenant primitive is a capability, never an ad-hoc
   user-space token.
3. **Rust-first.** New code is Rust unless the base it ports from is
   in C (DragonFlyBSD LWKT) — in which case wrap behind a Rust
   capsule ABI.
4. **Direct hardware access.** PCIe / USB / CXL / HIU paths minimize
   hops between hardware and the accelerator daemon.
5. **Verified base + specialization-only authoring.** Don't rewrite
   what's already verified. Reuse seL4's microkernel, Tock's capsule
   typing, DragonFly's LWKT, Redox's scheme. Author only the
   WaveTensor-specific layer.
6. **Formal-first verification.** Specifications and proofs land
   **before** the code they describe. Verus is the 1st-tier tool
   (Rust-native), Coq is reserved for high-level invariants Verus
   cannot express. PRs that introduce new privileged paths without
   their proofs do not merge — see `CONTRIBUTING.md` §5.

## 7. Cross-project relationships

| Project | Path | Relationship |
|---------|------|-------------|
| **WaveTensor** | `/home/ybi/WaveTensor/` | The accelerator. Y4 hosts it. Its HIU configuration surface (MMIO) is what Y4 maps to capabilities. **Authority order on the WaveTensor side:** `docs/wt64v1-architecture-guide/` = sole canonical spec → `rtl/` (clean-room reimplementation) = today's physical reality, not ABI → `.claude-memos/` = non-canonical → repo-root `*.v` / `tb_*.v` / `test_*.py` = **legacy, never an ABI source**. **WaveTensor side keeps `host_a_custom_hypervisor.md` as historical context only — the canonical Y4 design lives here.** |
| imads-hpo / imads-src | `/home/ybi/imads-*/` | HPO infrastructure that will eventually run as guest workloads on Y4. |

When working in this repo, do **not** edit WaveTensor source files
unless the change crosses into the WaveTensor host ABI (the canonical
guide's App. E configuration surface — translation entries, lease rotation,
masking key/nonce, entropy-health fault bit; §3.10 agreement). Y4 design
changes stay here.

Reading WaveTensor sources is allowed **read-only** (no writes, no git
state changes, no in-tree build/sim/formal runs — use a `git archive` copy
under `/var/tmp/` if something must run). Cite `file:line` together with
the WaveTensor commit sha and the verbatim phrase. Never carry legacy
(root `*.v`) content into messages to WaveTensor (clean-room). Change
requests go through `.local-requests-to/WaveTensor/` (mirrored to
WaveTensor `.local-requests-from/Y4/`); replies through
`.local-replies-to/WaveTensor/`.

## 8. How to work in this repo (Claude Code conventions)

- **Branch model:** `main` is the integration branch. Phase-gated
  feature work goes on topic branches (`p1/sel4-bootstrap`, etc.).
- **Build system:** single Cargo workspace (`Cargo.toml` at repo root).
  Top-level `justfile` orchestrates incremental and DAG builds via
  [`logicutils`](/home/ybi/logicutils) — `freshcheck` for hash-driven
  freshness, `stamp` for signature recording, `lu-par` for DAG-aware
  parallel execution. Sub-trees may have their own `justfile`.
- **Target architecture:** **x86_64 first** (Phase B). Other arches
  (aarch64 for handheld/SoC) added when their form factor work begins.
  **Explicit exception (user decision 2026-10-31, reaffirmed
  2026-11-14):** the Y4-FIP arch tuning (`fip/arch` — x86_64 · AArch64 ·
  RV64, cfg-selected) stays in the workspace for all three arches, gated
  by `bare-metal` (AArch64 / RV64GC no_std builds) and `fip-qemu`
  (qemu-user tests).  It is a leaf crate with no form-factor code; other
  arch *backends* (`hw_mechanism_abstraction.md` §5 step 3) still wait for
  their form factor.
- **External dependencies:** **hybrid** — non-Rust upstream
  (seL4, Limine) as `git submodule` under `third_party/`; Rust crates
  reused from upstream (Tock parts, etc.) via cargo `[patch.crates-io]`
  + git deps in workspace `Cargo.toml`. Submodule pins:
  **seL4 = 16.0.0**, **Limine = v12.9.4** (stable series pins).
- **CMake invocation wrapping (`boot/`, future capsule build):**
  **logicutils-only**. Per-form-factor cmake `-D` flags live in
  `boot/<subsystem>.rules` (consumed by `lu-rule`); matrix execution
  via `lu-par`; freshness via `freshcheck`/`stamp`. No xtask, no
  cargo-make, no CMakePresets — single source-of-truth in the
  logicutils rule files.
- **Phase B implementation order:** `proofs/` build harness first
  (Verus + Coq + CI gate) → `boot/` (Limine → seL4 QEMU) → `ipc/` and
  `alloc/` in parallel → `capsules/` (non-HIU). HIU-touching work
  (`hiu/`, lease runtime) deferred until `docs/hiu_abi.md` was `v1.0
  frozen` — done 2026-10-22; the WaveTensor version-value commit
  (`40de875`) landed and Y4 checked the device values on 2026-10-27, so
  real-device binding now waits only on Y4's platform registry entry
  and `hiu/` (the version-word Verus spec landed 2026-11-14,
  `proofs/verus/src/lease/version.rs`).
- **Git hooks:** `tools/git-hooks/` is committed. Fresh clones must run
  `just install-hooks` once to wire `core.hooksPath`. The pre-commit
  hook mirrors Claude Code memory into `.claude-memories/` (also
  triggered by the Claude Code Stop hook in `.claude/settings.json`)
  and stages the diff so the in-repo backup ships with each commit.
  The pre-push hook is the automatic CI (2026-10-31): it runs
  `just ci-push` — fmt-check · lint · test · bare-metal (x86_64 /
  AArch64 / RV64GC no_std crates + root task) · msrv · fip-prelint
  (portable-fip's MIR checker: workspace clean + pinned verdicts of the
  `fip/prelint` fixture, 2026-11-12) · proofs, then the
  AArch64 / RV64GC fip tests under qemu-user at idle priority — and
  blocks the push on red.  Gates are hash-stamped (inputs include
  rust-toolchain.toml, Cargo.lock, the justfile and a toolchain
  fingerprint), so unchanged inputs are skipped.
- **Commits:** DCO sign-off mandatory (`git commit -s`). PRs without
  sign-off do not merge.
- **Style:** `cargo fmt` + `cargo clippy -- -D warnings` clean. C
  ports follow the upstream's `clang-format` preset. Imperative-mood
  commit subjects, subsystem-prefixed (`hiu: rekey partition after XLATE_FLUSH on
  lease rotation`).
- **Verification gating:** new privileged code paths require their
  Verus/Coq artifacts in the same PR. Bug fixes that don't change
  specified behavior are exempt.
- **Memory:** project memory is at
  `/home/ybi/.claude/projects/-home-ybi-Y4/memory/` — preserve
  cross-project knowledge there (especially the WaveTensor relationship
  and the bootloader exclusion list).
- **External name:** "Y4" is the official project name and is
  reserved per Apache-2.0 §6 (no trademark grant). Forks must rename.

## 9. Quick links

- Canonical design: `docs/architecture.md`
- VMM 아키텍처 (ARCH-II'): `docs/vmm_arch.md`
- AMD-V 안전장치 (S1~S14 + AV1~AV20): `docs/amdv_safety.md`
- seL4 fork 정책: `docs/sel4_fork_policy.md`
- Verus → Isabelle/HOL 번역기: `docs/verus_to_isabelle.md`
- Power management 안전장치 (S15~S23 + AV21~AV40): `docs/power_safety.md`
- Power management 아키텍처: `docs/power_arch.md`
- CPU virtualization vendor-neutrality (AMD-V ↔ Intel VT-x): `docs/cpu_virt_compat.md`
- HW/플랫폼/디바이스 메커니즘 추상화 정책 (realization 은 spec 안 함): `docs/hw_mechanism_abstraction.md`
- 설계 결정 메모 (`.brainstormings/` 승격 — 횡단 원칙 P1~P11 + 주제별 digest): `docs/design_decisions.md`
- 게스트 ↔ 하이퍼바이저 ABI (Y4 ABI, v0 draft — SDK/driver 선행조건): `docs/y4_abi.md`
- License policy details: `docs/licensing.md`
- Phase plan + entry triggers: `docs/phase_plan.md`
- Contribution rules: `CONTRIBUTING.md`
- Reuse attributions: `NOTICE`
