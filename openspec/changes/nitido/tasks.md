# Tasks: Nitido Capability-Routed Selection

## Review Workload Forecast

| Field | Value |
|---|---|
| Current planning child | `design.md` + `tasks.md`; <=400 authored lines |
| Remaining implementation | 2,660-3,830 authored lines; 10 mandatory children plus 1 optional integration child |
| 400-line budget risk | High aggregate risk; each child <=400 |
| Delivery | Forced feature-branch-chain; no `size:exception` |

Decision needed before apply: No
Chained PRs recommended: Yes
Chain strategy: feature-branch-chain
400-line budget risk: High

`main <- feat/nitido` tracker PR #2 `<- ... <- feat/nitido-09` PR #11 `<- docs/nitido-10-accessibility-contract-v2` PR #12 `<- docs/nitido-11-accessibility-plan-v3 <- feat/nitido-12-windows-uia`.

Only `feat/nitido` targets `main`. This planning child targets PR #12; after its PR exists, Unit 01 targets this child. Every later child targets its immediate predecessor. Retarget/rebase polluted diffs.

## Preserved State and Policy

- Preserve `tools/native-spike/` contracts, mocks, and receipt schema as historical evidence only.
- Preserve `tools/native-spike/evidence/preflight.md` macOS/Windows readiness evidence.
- Preserve deterministic clipboard/focus guards and the Windows `Inconclusive` probe; they establish no accessibility acquisition or replacement authority.
- Preserve Unit 00 policy: >=2/5 stable `SourceBoundDirect` per OS; manual-paste fallback; Word/Google Docs Chromium plugins deferred; direct signed/notarized macOS with opt-in Accessibility; elevated/protected/secure, OCR/Screen Recording, injection/drivers, monitoring, hidden capture, metadata/helper proof excluded.

## Machine-Readable Implementation State

Only Units 01-10 are machine-readable mandatory work. Unit 11 remains optional and table-only; it does not gate verification or archive. Unit 01 on `feat/nitido-12-windows-uia` is the sole next child.

- [x] Unit 01 Windows UIA: satisfy the dependency and acceptance evidence in row 01 below.
- [ ] Unit 02 macOS AX: satisfy the dependency and acceptance evidence in row 02 below.
- [ ] Unit 03 Handoff: satisfy the dependency and acceptance evidence in row 03 below.
- [ ] Unit 04 Matrix: satisfy the dependency and acceptance evidence in row 04 below.
- [ ] Unit 05 Router: satisfy the dependency and acceptance evidence in row 05 below.
- [ ] Unit 06 UX: satisfy the dependency and acceptance evidence in row 06 below.
- [ ] Unit 07 Proxy: satisfy the dependency and acceptance evidence in row 07 below.
- [ ] Unit 08 Replacement: satisfy the dependency and acceptance evidence in row 08 below.
- [ ] Unit 09 Product: satisfy the dependency and acceptance evidence in row 09 below.
- [ ] Unit 10 Release: satisfy the dependency and acceptance evidence in row 10 below.

## Autonomous Work Units

| Unit / child -> base / target | Dependency and acceptance evidence | Runtime, rollback, exclusions |
|---|---|---|
| 01 Windows UIA `feat/nitido-12-windows-uia` -> this planning child / 250-350, <=400 | Sole next unit. RED `windows_uia_test`: unstable identity, provider/read failure, secure/protected/elevated/unsupported/read-only unavailable, content/focus change fail-closed, zero clipboard path, transient non-persistence, and no automatic write claim without CAS. Excluded classes use deterministic fail-closed policy tests; GREEN real harness covers only an owned standard-integrity supported target plus `UnavailableNonAtomic`. Unit 08 owns genuine conditional replacement. | Real WPF selected-text harness; revert `direct/windows_uia*.rs`; exclude clipboard, elevation, OCR, injection. |
| 02 macOS AX `feat/nitido-13-macos-ax` -> 01 / 250-350 | 01; equivalent pre/read/post, permission, protected, revision/reread RED/GREEN; inject the same conditional-write-boundary change after preliminary proof and prove zero mutation. | Signed test harness with opt-in AX; revert `direct/macos_ax*.rs`; exclude Screen Recording/helper proof. |
| 03 Handoff `feat/nitido-14-handoff` -> 02 / 150-250 | 02; RED fresh arm/second action, expiry, replay, cross-operation, zero early reads; GREEN `UserSupplied/Unknown`. | Arm-clock + clipboard spy; revert `handoff*.rs`; exclude implicit/hidden capture and monitoring. |
| 04 Matrix `feat/nitido-15-capability-matrix` -> 03 / 180-300 | 01-03; `capability_matrix_test` and five-app/OS route/read/write/focus/permission/fallback receipts; fail below direct threshold. | Real both-OS matrix; revert matrix/evidence; integrations receive no credit. |
| 05 Router `feat/nitido-16-router` -> 04 / 280-380 | 04 pass; RED route authority, purge, transient non-log/persist; GREEN production `SelectionAcquirer`. | Tauri fake adapters; revert native router; no provider call before authority. |
| 06 UX `feat/nitido-17-permission-ux` -> 05 / 180-280 | 05; test guidance-only `Unavailable`, explicit handoff, route-aware result/manual-paste controls. | Component/native-window harness; revert overlay/onboarding; no implicit reads. |
| 07 Proxy `feat/nitido-18-proxy` -> 06 / 300-400 | 05; auth/quota-before-provider, Free/Pro/quota, Pro offer payload (7.99 EUR monthly/69 EUR yearly), entitlement-verification failure, streams, cancellation, fidelity, and payload/log/persistence RED/GREEN. | Authenticated fake provider; revert proxy/contracts; vendors and server history excluded. |
| 08 Replacement `feat/nitido-19-replacement` -> 07 / 220-340 | 05,07; RED same original writable binding plus revision or same-provider reread; inject change after preliminary proof at the conditional-write boundary and prove zero mutation; changed/unproved content falls back. | Fake UIA/AX/integration targets; revert mutation router; no paste injection. |
| 09 Product `feat/nitido-20-product` -> 08 / 300-400 | 06-08; keyboard, overlay bounds, settings, lifecycle, local faults/history-policy tests, plus Pro offer presentation and tone-adjustment fixtures. | Native-window/store-fault harness; revert product surface; unresolved history cannot ship. |
| 10 Release `feat/nitido-21-release` -> 09 / 300-400 | 04,09; full tests plus installed both-OS route matrix, standard-user Windows, signed/notarized macOS, signing gate. | Clean install/reinstall; revert release evidence/workflows; Linux/mobile excluded. |
| 11 Optional integrations `feat/nitido-22-integrations` -> 10 / 250-380 per host | 10; execute only after explicit host approval; RED authenticated envelope, peer, nonce, expiry, replay, and host/instance/provider/target/payload/capability binding; not required for MVP viability, release, or archive. | OS-ACL IPC host; revert one adapter; Word/Docs remain deferred until approved. |

Focused commands: Units 01-04 `cargo test --manifest-path tools/native-spike/Cargo.toml <suite>`; 05/08/11 `cargo test -p desktop <suite>`; 06/09 `pnpm --filter desktop test <suite>`; 07 `pnpm --filter proxy test`; 10 `pnpm test && cargo test`.

Each unit records the focused command and exact result, runtime receipt, payload-free observability check, rollback boundary, exclusions, and authored line count before review. Split any unit before it exceeds 400 lines.
