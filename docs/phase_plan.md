<!-- SPDX-License-Identifier: Apache-2.0 -->
<!-- SPDX-FileCopyrightText: 2026 윤병익 (BYUNG-IK YEUN) and Y4 contributors -->

# Y4 Phase Plan

본 계획은 **WaveTensor RTL 의 실제 운용 전에 Y4 를 먼저 개발**한다는
사용자 결정을 반영한다. 원래 계획(WaveTensor Phase 0 → seL4 capability
스키마 도출)에서, Y4 는 운용 데이터 대신 **HIU ABI 명세** (`hiu_abi.md`)
를 capability 스키마의 입력으로 삼는다. 모든 하드웨어 의존 코드는
`mock` 뒤로 격리되어, FPGA 결합 전에도 모든 layer 가 빌드/검증 가능하다.

가장 큰 리스크는 ABI churn — RTL 이 나중에 모양이 바뀌면 Y4 가 비용을
흡수해야 한다. 이를 막는 단일 게이트가 **Phase A 의 HIU ABI 동결**.

## Phase A — 레포 기반 + 하드웨어 무관 문서

| 산출물 | 상태 |
|---|---|
| `LICENSE`, `NOTICE`, `README.md`, `CONTRIBUTING.md` | ✅ |
| `docs/architecture.md` (CC-BY-4.0 → Apache-2.0 inbound) | ✅ |
| `docs/licensing.md`, `docs/phase_plan.md` (본 문서) | ✅ |
| `docs/glossary.md` — 용어 사전 (2026-10-01 WaveTensor 정본 기준으로 재출처) | ✅ |
| `docs/hiu_abi.md` — **v1.0 frozen** (2026-10-22 양측 sign-off — WaveTensor 동결 sha `b16fc07` · Y4 동결 내용 `783b119`; 판 값 커밋 W8 `40de875` 착지 · Y4 장치 값 대조 2026-10-27 — 남은 것: 플랫폼 레지스트리 항목 → `hiu/` → 실장치 결속(판 워드 Verus 명세는 2026-11-14 착지 — `lease::version`); v1.0-rc4 = 2026-10-22 WaveTensor 동결 sha `b16fc07` · RTL 파도 W6 `efafb14` · 동결 뒤 사실 커밋 `395e5b1` · `22c76bb` 대조 — C1 · C2 해소, `[15]` 는 `[19]` 선례 귀속, `K_WALK` 소진은 step 기능만 끔, Y4 sign-off 문안을 조건부로 rc4 와 함께 보냄 — 남은 것: WT rc4 대조 · sign-off → `v1.0 frozen` → 판 값 커밋; v1.0-rc3 = 2026-10-18 WaveTensor 정본 spec 커밋 `f6bc4df` 대조 — D1–D4 답 · rc2 대조 답 반영: `[7]` = E.7 6항 OWN_SET 거절 하나 · `[15]` = 닫힌 넷 · step 워드 배치 동결 · `0xF0C` FP_SHAPE 신설; 남은 Y4 sign-off 차단 조건 = C1 동결 sha 서면 지명 · C2 `0xF08` `[1]` 읽기 순서 한 문장, 그 뒤 양측 sign-off → FP_SHAPE 배선 RTL 파도 → 판 값 커밋; v1.0-rc2 = 2026-10-16 WaveTensor rc1 대조 답 반영 — 창 거절 집합 W = `[5]` · `[6]` · `[7]` · `[15]`, D1 · D2 를 Y4 sign-off 차단 조건으로 올림; v1.0-rc1 = 같은 날 WaveTensor `e88f6f4` — `b81df18` 명확화 · RTL 파도 W0–W4 착지 대조 반영; v0.5 = 2026-10-09 정정 커밋 `8af46df` 대조 — Y4 요청 전부 착지; v0.4 = 같은 날 정본 spec 커밋 `6a25359` 대조; v0.3 = 같은 날 양측 확정, v0.2 = 2026-10-05 Y4 답, v0.1 = 2026-10-02 정본 부록 E 정합) | ✅ |
| `docs/lease_capability.md` — capability 스키마 v0.9 | ✅ |
| **`docs/hiu_abi.md` v1.0 동결 (Y4 + WaveTensor 양측 sign-off)** | ✅ 2026-10-22 |

**Phase A → Phase B 진입 트리거:** `docs/hiu_abi.md` 가 `v1.0 frozen`
으로 표시되고 `HIU_ABI_VERSION`(`0xFFC`) 비0 판 값이 양측 합의(WaveTensor 정본 §3.10)로 고정 — `(major << 16) | minor`, v1.0 = `0x0001_0000`(Y4 제안 · WaveTensor 동의 2026-10-05). 장치의 판 값 커밋은 sign-off 뒤, `0xF0C` FP_SHAPE 배선과 함께이거나 그 뒤다(`hiu_abi.md` §0, WaveTensor 정본 `f6bc4df` `03-hiu.typ:1655`).
*(HIU 와 무관한 Phase B 산출물은 본 동결 전이라도 진행 가능 —
실제로 Phase B 의 5개 단계는 모두 mock 위에서 완료됨.)*

## Phase B — seL4 base + 비-HIU 캡슐 (하드웨어 0 % 필요) ✅

본 단계의 모든 코드는 **QEMU + mock HIU** 로 빌드/실행/검증된다.

**구현 순서 (모두 ✅):**

| Step | 영역 | 마일스톤 | 결과 |
|---|---|---|---|
| 1 | `proofs/` Verus + Rocq 하네스 + CI gate | placeholder + 모듈 트리 | **181 verified, 0 errors** (스냅샷; `just verus` 권위) |
| 2 | `boot/` Limine → seL4 QEMU | seL4 boot path reached | qemu boot OK |
| 3a | `ipc/` Rust 크레이트 — scheme + LWKT msgport hybrid | open/send/wait/forward/abort/priority | **18 tests** |
| 3b | `alloc/` Rust 크레이트 — DragonFly SLAB + hardened backend | bump + slab + scudo contract + integrated | **22 tests** |
| 3c | `scudo-sys/` LLVM scudo C++ FFI | link smoke + alloc/free | **4 tests** + alloc 의 `--features scudo` 시 +2 |
| 3d | Verus refinement proofs (alloc + ipc) | `assume()` → constructive | **10 invariant 추가** |
| 4 | `capsules/` Tock isolation + PCIe enum | C1–C3, P1–P3 | **16 tests** |
| 5 | `kernel/` root task | "Hello, Y4" on serial | `qemu-smoke` PASS |

**확정된 build/dev 결정 (durable, `MEMORY/y4_build_decisions.md`):**

- **D1** Cargo workspace + per-subtree justfile + logicutils
  (`freshcheck`/`stamp`/`lu-par`).
- **D2** x86_64 only first (Phase B 전 단계).
- **D3** hybrid 의존 통합 — non-Rust upstream (seL4 16.0.0, Limine v12.9.4 — 2026-10-23 v12.6.1 에서 갱신)
  은 git submodule; Rust crate 는 cargo `[patch.crates-io]` + git deps;
  LLVM scudo 는 pin-file + `just scudo-fetch` 로 vendored on demand.
- **D4** Phase B 구현 순서 (위 표).
- **CMake wrapping** logicutils-only (`boot/<sub>.rules` + `lu-rule` +
  `lu-par`). xtask / cargo-make / CMakePresets 모두 제외.

**Phase B → Phase C 진입 트리거:** ✅ 도달 — `qemu-smoke` 가 root task
greeting 까지 검증, 모든 Verus 명세 머지 완료.

## Phase C — Mock HIU 위 lease 런타임 + 첫 게스트 호스팅 (여전히 하드웨어 0 %)

| 산출물 | 비고 |
|---|---|
| `hiu/mock/` — `hiu_abi.md v1.0` 그대로 구현하는 Rust mock | QEMU MMIO BAR 노출 |
| `hiu/` lease capability 런타임 | mock 위 동작, 동시 임대 ≤ `0xFF8[7:0]` ≤ 4 |
| 임대 회전 (E.9 6항: 드레인(결속된 파티션일 때) → `0xE00` flush → `0xEA0`/`0xE80`/`0xEA4` → `0xEBC` · `0xEC0[8]` 하강 · `0xF80` 확인) · 임대 전환 (드레인 → `0xE14` ACTIVE_PART) · `(키, 논스)` 쌍 유일성 = Y4 의무 | Verus 불변식 선행 |
| 멀티테넌트 격리 시나리오 통합 테스트 | 전부 mock 기반 |
| `FAULT_STATUS[17]`(엔트로피 건강성, `0xF84` W1C) 처리 stub + 호스트 측 키·논스 엔트로피 원천 | mock entropy seed |
| **첫 게스트 호스팅 (별도 repo `y4-hypercall`)** | Alpine Linux mini-rootfs. **virtio paravirt only** (게스트 자체 PCIe driver 는 Phase D). 첫 PoC = ramdisk + serial console (G-disk/network/display 결정 G3 통과 후). VMM 위치 = `y4-hypercall` repo. |
| **하드웨어 driver 일부** (별도 repo `y4-drivers`) | virtio-net/blk + e1000e + AHCI + NVMe 1.x + XHCI 1차 PR 범위. Phase C 기간 중 병렬로 진행 |

**Phase C → Phase D 진입 트리거:** mock 기반 멀티테넌트 격리 시나리오
의 atomic-rotate 시퀀스가 Verus 명세 + 통합 테스트 양쪽으로 통과 +
첫 게스트의 virtio paravirt 동작 확인.

> **AMD-V (SVM) 결정 + VMM 아키텍처 (2026-05-04):** seL4 15.0.0 의
> `KernelVTX` 는 Intel VT-x 전용. 현 호스트가 AMD Ryzen APU.  **길 1
> + ARCH-II' 채택** — D1a (seL4 측 raw-SVM syscall 패치) +
> **capsule-decomposed VMM** (10 capsule + thin orchestrator) + Verus
> 부분 증명 + VeriSMo 의 **2-layer concurrency 증명 기법 영감** (코드
> import 0).
> spec: `docs/amdv_safety.md` (14 안전장치 catalog) + `docs/vmm_arch.md`
> (capsule 분해 디자인).
> 4 길 (D1/NOVA/Hyperkernel/SVSM) + Atmosphere/VeriSMo 사실 확인 결과는
> `.claude-notes/amd-v-verified-survey.md`.
>
> **fork 호환성 contract:** Strictly Additive Fork — `docs/sel4_fork_policy.md`.
> upstream seL4 의 모든 회귀 테스트가 Y4 fork 에서도 pass 보장.
>
> **Phase C 진입 전 차단 의존 (이 순서):**
> 1. ✅ `docs/amdv_safety.md` v1.0 frozen *(2026-05-05, Phase 4)*
> 2. ✅ `docs/vmm_arch.md` v1.0 frozen *(2026-05-05, Phase 4)*
> 3. ✅ `docs/sel4_fork_policy.md` v1.0 frozen *(2026-05-05, Phase 4)*
> 4. ✅ `docs/verus_to_isabelle.md` v1.0 frozen *(2026-05-05, Phase 4)*
>    — `y4-verus2isabelle` 번역기 구현 PR 진입 가능
> 4-vn. (대기) `docs/cpu_virt_compat.md` v0 신설 (2026-05-07) — v1.0
>    frozen 은 짝 doc (1~4) 의 v1.x patch cycle 또는 별도 마킹.  Intel
>    VT-x backend 본격 진입은 v1.x patch (cpu_virt_compat §6 path)
> 5. (열림) seL4 측 D1a C 패치 (`CONFIG_Y4_AMDV` gate, default OFF) —
>    PR-1, 회귀 게이트 통과
> 6. (열림) **vmrun-orchestrator + 10 capsule 첫 PR** (`Y4/vmrun-
>    orchestrator/` + `Y4/capsules/vmm-*/` 의 신규 11 workspace member)
>    + Verus 명세 본문 — PR-2 / PR-3
> 7. (열림) `y4-hypercall` 재정의 — Phase D 의 R-α/R-γ + S14 사용자
>    CLI 도구 repo (core VMM 코드는 Y4 워크스페이스 안)
> 8. (열림) **PR-5 power-mgr** — ✅ `docs/power_safety.md` v1.0 frozen
>    *(2026-05-07, Phase 4-power)* + ✅ `docs/power_arch.md` v1.0
>    frozen *(2026-05-07, Phase 4-power)* → `Y4/power-orchestrator/`
>    + `Y4/capsules/pm-*/` 의 신규 7 workspace member + Verus 명세
>    (AV21~AV40, AV28-D Phase D forward-compat).  S15~S23 안전장치
>    catalog + sub-PR 4 분할 (PR-5a~d, power_arch §4.4)
>
> 4 는 5–6 과 시간상 병렬. 6 의 contribute-back PR 은 도구 산출물
> (Isabelle `.thy` skeleton) 함께 제출 — PR-4 짝.  8 은 5~7 과 병렬
> 가능 — power_safety.md / power_arch.md 의 v1.0 cycle 은 ARCH-II'
> 짝 frozen 과 무관 (별도 cycle).
>
> **위 단계 완료 후에 y4-drivers / capsules 깊이 작업 진입.**
> *(기존 문면은 "위 7 단계" 였으나 목록은 그 이전부터 1~8 + 4-vn 으로
> 8+ 항이었다 — 수 불일치는 이 주석 이전부터 존재.  숫자를 임의로
> 고치지 않고 항 수 표현만 중립화한다.)*
>
> **게스트 ↔ 하이퍼바이저 ABI spec 은 위 목록에 없다 — 의도다.**
> 사용자 방침(2026-08-30)은 「**Y4용 드라이버 및 SDK** 개발을 위해서는
> 구체적인 Y4 ABI부터 먼저 확정해야 함」이라 적었다.  이것은 바로 위
> 줄의 **y4-drivers 진입**에 걸리는 선행 조건이지, Phase C 자체(첫
> 게스트 부팅 · seL4 D1a 패치 · VMM capsule)의 차단 의존이 아니다.
> 방침은 Phase C 를 막는다고 말하지 않았고, 이 문서도 그렇게 읽지
> 않는다.
>
> **갱신 (2026-09-14, 사용자 지시):** 그 spec 이 이제 **`docs/y4_abi.md`**
> (v0 draft — 게스트↔하이퍼바이저 ABI: hypercall + capability + 가상 디바이스)
> 로 **존재**한다.  여전히 Phase C *본체* 차단 의존이 아니라 **y4-drivers
> 진입 선행조건**(그 문서 v1.0 frozen 시).
>
> 관련 사실 (등재만 하고 일정을 정하지 않는다):
> - 그 표면은 `hiu_abi.md` 가 정의하는 것이 **아니다** — 방향이
>   반대다 (`glossary.md` §11 의 표: 그 문서는 A, 여기서 문제되는 것은
>   최소한 B 를 포함한다).
> - **소재지 미정**: `amdv_safety.md` §S7.2 는 hypercall ABI spec 을
>   `y4-hypercall` repo 로 미루나, ⓐ 그 repo 는 디스크에 없고 ⓑ
>   ARCH-II' 채택 때 `vmm_arch.md` §5.3 에서 「사용자측 CLI / API
>   tooling repo」로 재정의되어 core spec 의 집이 아니게 되었다 (위
>   목록 7 이 그 재정의를 승계한다).
> - `lease_capability.md` §3.2 는 게스트의 cap 취득 경로가 IPC 인지
>   hypercall 인지 MMIO trap 인지 명시하지 않는다.
> - **미결**: 방침이 말한 「구체적인 Y4 ABI」가 `glossary.md` §11 의
>   어느 표면인지, spec 의 소재지가 어디인지, 그리고 이 선행 조건이
>   위 5~8 과 시간상 어떤 관계인지 — **셋 다 사람이 정한다.**
>   (`.claude-memories/y4_toolchain_and_abi_policy.md` §6-4 · §6-9)

## Phase D — 실제 WaveTensor RTL 결합 + PCIe passthrough

WaveTensor 측이 FPGA 타이밍 클로저를 통과한 시점에 진입.

| 산출물 | 비고 |
|---|---|
| mock HIU 를 PCIe BAR 바인딩 캡슐로 교체 | ABI 동결 덕에 **캡슐 교체만으로 끝나야 함** |
| Conformance 테스트: mock vs RTL 동일 ABI trace | regression gate |
| 형상별 부팅 검증 (서버 / 랩톱 / 랙 / 핸드헬드+독 / SoC) | 5 형상 |
| 성능 특성화 + 회귀 게이트 | latency 분포 표 |
| **PCIe device passthrough 인프라** | IOMMU passthrough + per-device BAR cap + IRQ remap + VFIO-eq API. **게스트가 자체 driver 로 hardware 직접 접근하는 보장이 본 단계에서 성립** (Phase B/C 의 게스트는 virtio paravirt only). |
| **하드웨어 driver 확장 PR 들** (별도 repo `y4-drivers`) | Wi-Fi 칩셋 1 개, USB4/Thunderbolt 4, NVMe 2.x, 이동통신 1 모뎀 등 장기 로드맵 항목 진입 |
| **R-α `/dev/kvm` ioctl 프록시** | 게스트가 KVM-기반 VM (QEMU/Firecracker/Kata/최신 VBox/Android emulator) 실행 시 host (Y4-VMM) 에 sibling VM 생성으로 자동 redirect. S9 (nested SVM 차단) 의 우회 — verification 표면 작게 유지 |
| **R-γ paravirt agent** | 비-KVM VM 매니저 (legacy VBox vboxdrv, VMware) 용 wrapper agent + paravirt sibling-VM-create API. R-α 보완 |
| **GPU passthrough** | Waydroid 가속 등 게스트 그래픽 워크로드 활성화 (Waydroid 는 nested virt 무관 — LXC 기반) |

**Phase D → Phase E 진입 트리거:** mock vs RTL conformance 가 모든 ABI
경로에서 일치 + 5 형상 booting + 외부 보안 민감 워크로드 1 개 이상.

## Phase E — Formal-verified 인증 트랙 + 외부 출시

| Track | Standard |
|-------|----------|
| Medical | FDA 510(k) |
| Aviation | DO-178C |
| Financial | FIPS 140-3 |

formal-first 가 세 트랙 모두 병렬 진입을 가능하게 한다. 우선순위는 외부
수요로 결정. 인증 dossier + 서명 릴리스 아티팩트 공개.

## Cross-phase notes

- **Cumulative validation.** 각 phase 경계는 운용 데이터(또는 mock 검증)
  + 증명 산출물 양쪽을 요구. 시간만으로는 진입하지 않음.
- **Mock-first invariant.** Phase B–C 의 모든 코드는 RTL 없이 빌드/테스트
  가능해야 한다. RTL 의존이 새는 PR 은 머지 금지.
- **Driver tier order:** DragonFlyBSD (1st) → NetBSD via rump (2nd) →
  Linux GPL capsule (3rd, 격리). `licensing.md` §"Linux driver tier".
- **Bootloader stays Limine** 전 phase. Phase E 인증 트랙이 trust-chain
  요구로 4th-tier (coreboot+payload) 를 강제할 때만 변경.

## 원래 계획과의 차이 요약

| 항목 | 이전 계획 | 현 계획 |
|---|---|---|
| 진입 트리거 | WaveTensor Phase 0 운용 데이터 + RTL FPGA 검증 | HIU ABI 동결 (양측 sign-off) |
| capability 스키마 도출 | 운용 데이터로부터 도출 | ABI 명세로부터 도출 |
| 하드웨어 결합 시점 | Phase 1 부터 | Phase D 부터 (B/C 는 mock) |
| ABI churn 리스크 | 낮음 (실측 후 작성) | **중간** — `hiu_abi.md` 동결로 완화 |

본 변경은 CLAUDE.md §2 의 "Phase 1 entry trigger" 기재를 무효화한다.
CLAUDE.md 다음 갱신 시 본 phase_plan 으로 포인터 일원화 예정.
