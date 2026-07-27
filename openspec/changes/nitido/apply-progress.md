# Apply Progress: Nitido

## Current Plan

- Mandatory implementation state: 1/10 Units 01-10 complete.
- Sole next unit: Unit 02 macOS AX after this Windows UIA child.
- Optional scope: Unit 11 remains optional and does not gate verification or archive.
- Authority boundary: all entries below are historical spike evidence and are non-authoritative for UIA, AX, or product completion.

## Historical Spike Ledger

## Slice

- Delivery: feature-branch-chain child `feat/nitido-01-spike-core` targeting `feat/nitido`.
- Boundary: disposable `tools/native-spike/` contract scaffold and human preflight for tasks 1.1–1.2 only.
- Status: tasks 1.1 and 1.2 are complete. Tasks 1.3 and later remain untouched.

## Cumulative Work

- Added the local `native-spike` Cargo manifest without creating the future root workspace.
- Added receipt types for snapshots, source identity, operation tokens, write markers, and platform evidence.
- Added a deterministic mocked capture port that records Copy dispatches and drains queued receipts in order.
- Added unit tests for dispatch recording and deterministic receipt observation.
- Added a non-evidentiary macOS/Windows preflight checklist for devices, applications, permissions, and certificates.
- Formatted the local native-spike crate after installing the missing stable `rustfmt` component; this changed formatting only in `tools/native-spike/src/ports.rs`.

## Verification History

| Evidence | Command / scenario | Exact result |
|---|---|---|
| Prior format check | `cargo fmt --manifest-path "tools/native-spike/Cargo.toml" -- --check` | Not run in the prior batch because Cargo was unavailable on `PATH`. |
| Prior unit test | `cargo test --manifest-path "tools/native-spike/Cargo.toml"` | Not run in the prior batch because Cargo was unavailable on `PATH`. |
| Preflight content check | `rg -q "five heterogeneous applications" tools/native-spike/evidence/preflight.md`; `rg -q "standard non-elevated user" tools/native-spike/evidence/preflight.md`; `rg -q "Redact selected text" tools/native-spike/evidence/preflight.md` | Exit 0; 3 required preflight assertions passed. |

## Recovery Verification Evidence

| Evidence | Command / scenario | Exact result |
|---|---|---|
| Toolchain | `rustc --version`; `cargo --version`; `rustup component list --installed` | Rust 1.97.1, Cargo 1.97.1, and `rustfmt-x86_64-pc-windows-msvc` installed. |
| Initial format check | `cargo fmt --manifest-path tools/native-spike/Cargo.toml -- --check` | Failed before formatting because `cargo-fmt.exe` was not installed for stable. |
| Formatter recovery | `rustup component add rustfmt`; `cargo fmt --manifest-path tools/native-spike/Cargo.toml` | Exit 0; installed rustfmt and formatted only the local manifest crate. |
| Focused format check | `cargo fmt --manifest-path tools/native-spike/Cargo.toml -- --check` | Exit 0; formatting check passed. |
| Focused unit test | `cargo test --manifest-path tools/native-spike/Cargo.toml` | Exit 0; 2 unit tests passed, 0 failed; 0 doc-tests run and passed. |
| Runtime harness | N/A | Task 1.1 contains a deterministic mock-port contract only; no native application adapter, binary harness, or real-app evidence exists. No real native application evidence is claimed. |
| Rollback boundary | Delete `tools/native-spike/` plus the task-1.1 checkbox and this progress metadata. | Removes only this disposable spike-core scaffold and its verification record; no root workspace or product code was introduced. |

## Task State

- [x] 1.1 Create `tools/native-spike/` Cargo tests, mocked ports, and receipt schema. Local format and focused tests pass.
- [x] 1.2 Parallel native-spike preflight evidence.
- [ ] 1.3 RED workflow safety cases.
- [ ] 1.4 Disposable native ports and guards.

## Changed Files

- `tools/native-spike/Cargo.toml`
- `tools/native-spike/src/lib.rs`
- `tools/native-spike/src/receipt.rs`
- `tools/native-spike/src/ports.rs`
- `tools/native-spike/evidence/preflight.md`
- `openspec/changes/nitido/tasks.md`
- `openspec/changes/nitido/apply-progress.md`

## Review Budget and Recovery Target

- Authored candidate: 262 additions plus deletions across the scoped candidate; 138 lines remain below the 400-line budget. No product files or later tasks were added.
- The recovery target changed: `tools/native-spike/src/ports.rs` was Cargo-formatted and the task/progress evidence now records passing Cargo verification.
- This replaces the prior unavailable-Cargo evidence with a new, honest recovery verification target. It does not establish Phase-1 real-app viability evidence.

## Attribution Guard Slice

- Delivery: feature-branch-chain child `feat/nitido-02-attribution-guard` targeting `feat/nitido-01-spike-core`.
- Boundary: deterministic mock receipt validation only. The workflow accepts text only when the observed receipt matches the dispatched source and operation and carries positive mock attribution evidence.
- Fail-closed behavior: unattributed, source-mismatched, and operation-mismatched receipts yield `Rejected`; rejected decisions contain no text and cannot become an accepted capture result for future proxy or replacement boundaries.
- Task state: 1.3 and 1.4 remain unchecked because this slice does not cover competing first writes, post-final-poll completion, cancellation/quiescence, marker cleanup faults, focus theft, or native platform adapters.

## RED-to-GREEN Evidence

| Phase | Command / scenario | Exact result |
|---|---|---|
| RED | `cargo test --manifest-path "tools/native-spike/Cargo.toml" workflow_test` after adding deterministic acceptance/rejection tests and before guard implementation | Exit 101; compilation failed with `E0432` because `capture_once` and `CaptureDecision` did not exist. |
| GREEN format | `cargo fmt --manifest-path "tools/native-spike/Cargo.toml" -- --check` | Exit 0; formatting check passed. |
| GREEN tests | `cargo test --manifest-path "tools/native-spike/Cargo.toml" workflow_test` | Exit 0; 2 tests passed, 0 failed, 2 filtered out. |

## Work Unit Evidence

| Evidence | Result |
|---|---|
| Focused test command and exact result | `cargo test --manifest-path "tools/native-spike/Cargo.toml" workflow_test` — exit 0; 2 passed, 0 failed, 2 filtered out. |
| Runtime harness command/scenario and exact result | Same deterministic mocked `CapturePort` harness — exit 0; proves three rejected receipt variants never return `Accepted`, and one source/operation/evidence-matched receipt returns accepted text. Native OS runtime evidence is N/A for this deliberately adapter-free slice. |
| Rollback boundary | Revert `tools/native-spike/src/lib.rs`, `tools/native-spike/src/workflow.rs`, `tools/native-spike/src/workflow_test.rs`, and this section. This removes only the receipt-attribution guard; prior spike contracts and preflight remain intact. |

## Partial Task Progress

- [ ] 1.3 Partial: deterministic RED cases now cover unattributed, source-mismatched, operation-mismatched rejection and one valid attributed acceptance. Remaining: competing first write, ambiguous attribution beyond mock flags, post-final-poll completion, cancellation/quiescence success, unavailable quiescence, marker faults, and focus theft.
- [ ] 1.4 Partial: guard prevents rejected receipt text from becoming accepted capture output. Remaining: tokenized lifecycle, platform-evidenced adapters, poll expiry/quiescence or guarded late drainage, exact-marker restoration, and viability failure recording for unavailable proof.

## Attribution Guard Review Budget

- Current child candidate relative to `feat/nitido-01-spike-core`: 231 authored additions, 0 deletions; within the 400-line budget and below the 350-line target.
- No generated `Cargo.lock` or crate-local `target/` directory is retained. Cargo build output is external under `C:\Users\Windows\AppData\Local\Temp\opencode\nitido-02-attribution-guard-target`.

## Competing-First-Write Guard Subset

- Boundary: the first observed post-dispatch receipt is terminal. A foreign or ambiguous first receipt returns `Rejected`; the workflow does not read past it to accept a later valid receipt.
- RED: `cargo test --manifest-path "tools/native-spike/Cargo.toml" workflow_test::rejects_a_competing_first_write_without_reading_a_later_valid_receipt` exited 101 before mock observation inspection existed (`E0599`: missing `pending_observations`).
- GREEN format: `cargo fmt --manifest-path "tools/native-spike/Cargo.toml" -- --check` exited 0.
- GREEN focused test: the same command exited 0; 1 passed, 0 failed, 4 filtered out.
- GREEN full crate: `cargo test --manifest-path "tools/native-spike/Cargo.toml"` exited 0; 5 unit tests passed, 0 failed; 0 doc-tests passed.

## Competing-Write Work Unit Evidence

| Evidence | Result |
|---|---|
| Focused test | Competing foreign first receipt followed by valid attributed receipt — exit 0; decision is `Rejected` and one later receipt remains unobserved. |
| Runtime harness | Deterministic `MockCapturePort` queue — exit 0; proves the capture boundary consumes only the first foreign receipt and never promotes later text. Native OS runtime is N/A because adapters remain out of scope. |
| Rollback boundary | Revert `tools/native-spike/src/ports.rs`, the competing-write test in `tools/native-spike/src/workflow_test.rs`, and this section. The pre-existing receipt guard and all earlier evidence remain intact. |

## Updated Partial Task Progress

- [ ] 1.3 Partial: competing foreign first write is now deterministic and fail-closed; source/operation/unattributed mismatches and valid acceptance remain green. Remaining: ambiguous platform evidence beyond mock flags, post-final-poll completion, cancellation/quiescence success, unavailable quiescence, marker faults, and focus theft.
- [ ] 1.4 Partial: first observed ambiguity is terminal and cannot be skipped for later text. Remaining: tokenized lifecycle, platform-evidenced adapters, poll expiry/quiescence or guarded late drainage, exact-marker restoration, and viability failure recording for unavailable proof.

## Quiescence Guard Slice

- Delivery: feature-branch-chain child `feat/nitido-03-quiescence-guard` targeting `feat/nitido-02-attribution-guard`.
- Boundary: a bounded capture poll now requests cancellation through `CapturePort` after its final permitted empty poll. Confirmed quiescence returns `TimedOutQuiescent`; unavailable proof returns distinct `QuiescenceUnavailable`. Both variants contain no text.
- Fail-closed behavior: a queued receipt after final-poll expiry remains unread after cancellation is requested. A valid attributed receipt observed within the permitted window retains the existing `Accepted` result.
- Task state: 1.3 and 1.4 remain unchecked; this slice excludes platform adapters, safe late drainage, marker restoration, focus, and the remaining deterministic cases.

## Quiescence RED-to-GREEN Evidence

| Phase | Command / scenario | Exact result |
|---|---|---|
| RED | `cargo test --manifest-path "tools/native-spike/Cargo.toml" workflow_test` before the port/workflow implementation | Exit 101; compilation failed with `E0432`/`E0599` because `Quiescence`, `capture_with_poll_limit`, `MockCapturePort::with_polls`, and safe terminal decision variants did not exist. |
| GREEN format | `cargo fmt --manifest-path "tools/native-spike/Cargo.toml" -- --check` | Exit 0 after formatting the new tests. |
| GREEN focused | `cargo test --manifest-path "tools/native-spike/Cargo.toml" workflow_test` | Exit 0; 6 passed, 0 failed, 2 filtered out. |
| GREEN full crate | `cargo test --manifest-path "tools/native-spike/Cargo.toml"` | Exit 0; 8 unit tests passed, 0 failed; 0 doc-tests passed. |

## Quiescence Work Unit Evidence

| Evidence | Result |
|---|---|
| Focused test command and exact result | `cargo test --manifest-path "tools/native-spike/Cargo.toml" workflow_test` — exit 0; 6 passed, 0 failed, 2 filtered out. |
| Runtime harness command/scenario and exact result | Deterministic `MockCapturePort` poll queue — exit 0; final-poll expiry calls the cancellation/quiescence port once, preserves a queued late receipt, returns no text for confirmed or unavailable proof, and accepts an in-window valid receipt. Native OS runtime is N/A because platform adapters are deliberately out of scope. |
| Rollback boundary | Revert the quiescence additions in `tools/native-spike/src/ports.rs`, `tools/native-spike/src/workflow.rs`, `tools/native-spike/src/workflow_test.rs`, and this section. This removes only bounded-poll cancellation and terminal decisions while retaining prior receipt-attribution guards. |

## Current Partial Task Progress

- [ ] 1.3 Partial: deterministic final-poll expiry, confirmed quiescence, unavailable quiescence, no-late-promotion, and in-window acceptance now pass. Remaining: ambiguous platform evidence beyond mock flags, safe attributed late drainage, marker faults, and focus theft.
- [ ] 1.4 Partial: deterministic cancellation/quiescence contract fails closed with distinct no-text terminal states. Remaining: tokenized platform lifecycle, platform-evidenced adapters, guarded late drainage, exact-marker restoration, and viability failure recording.

## Quiescence Guard Review Budget and Cleanup

- Current child candidate relative to `feat/nitido-02-attribution-guard`: 141 authored additions plus 12 deletions in source/tests before progress metadata; within the 350-line target and 400-line hard limit.
- Cargo used `CARGO_TARGET_DIR=C:\Users\Windows\AppData\Local\Temp\opencode\nitido-03-quiescence-{red,green}`. Both external target directories and regenerated `tools/native-spike/Cargo.lock` were removed; no crate-local `target/` remains.

## Exact-Marker Restoration Slice

- Delivery: feature-branch-chain child `feat/nitido-04-marker-restore` targeting `feat/nitido-03-quiescence-guard`.
- Boundary: deterministic snapshot and cleanup guard only. Before capture, the workflow snapshots original text and requires the immediately read marker to agree with that snapshot. Cleanup restores only when the current marker exactly equals the recorded operation-owned marker.
- Fail-closed behavior: a different marker preserves current data regardless of content equality. Unavailable marker proof returns `PreservedNoMarkerProof` without issuing a restore.
- Task state: 1.3 and 1.4 remain unchecked. This slice excludes platform adapters, token lifecycle, safe late drainage, focus, and full viability recording.

## Exact-Marker RED-to-GREEN Evidence

| Phase | Command / scenario | Exact result |
|---|---|---|
| RED | `$env:CARGO_TARGET_DIR='C:\Users\Windows\AppData\Local\Temp\opencode\nitido-04-marker-restore-red'; & "C:\Users\Windows\.cargo\bin\cargo.exe" test --manifest-path "tools/native-spike/Cargo.toml" workflow_test` after adding tests and before production changes | Exit 101; 10 compile errors (`E0432`/`E0599`) for missing snapshot/cleanup APIs and mock marker controls. |
| GREEN format | `& "C:\Users\Windows\.cargo\bin\cargo.exe" fmt --manifest-path "tools/native-spike/Cargo.toml" -- --check` | Exit 0. |
| GREEN focused | `& "C:\Users\Windows\.cargo\bin\cargo.exe" test --manifest-path "tools/native-spike/Cargo.toml" workflow_test` | Exit 0; 11 passed, 0 failed, 2 filtered out. |
| GREEN full crate | `& "C:\Users\Windows\.cargo\bin\cargo.exe" test --manifest-path "tools/native-spike/Cargo.toml"` | Exit 0; 13 unit tests passed, 0 failed; 0 doc-tests passed. |

## Exact-Marker Work Unit Evidence

| Evidence | Result |
|---|---|
| Focused test command and exact result | `workflow_test` exit 0; 11 passed, 0 failed, 2 filtered out. It covers authoritative pre-capture snapshot, owned-marker restoration, later different-marker/different-text preservation, identical-text race preservation, and unavailable marker proof. |
| Runtime harness command/scenario and exact result | Deterministic `MockCapturePort` clipboard scenario exit 0. Native OS runtime is N/A because platform adapters are explicitly out of scope for this child. |
| Rollback boundary | Revert exact-marker additions in `tools/native-spike/src/ports.rs`, `workflow.rs`, `workflow_test.rs`, and this section. Earlier capture attribution and quiescence guards remain intact. |

## Updated Partial Task Progress

- [ ] 1.3 Partial: adds deterministic marker snapshot/restoration race tests. Remaining: ambiguous platform evidence, safe attributed late drainage, marker write faults, and focus theft.
- [ ] 1.4 Partial: exact-marker cleanup now restores only owned writes and preserves mismatched or unverifiable marker states. Remaining: tokenized platform lifecycle/adapters, guarded late drainage, complete marker fault coverage, and viability-failure recording.

## Exact-Marker Review Budget and Cleanup

- Current child candidate relative to `feat/nitido-03-quiescence-guard`: source/tests are 158 authored additions plus 3 deletions before this progress entry; the whole child remains within the 350-line target and 400-line hard limit.
- Cargo used `CARGO_TARGET_DIR=C:\Users\Windows\AppData\Local\Temp\opencode\nitido-04-marker-restore-{red,green}`. Both external targets and regenerated `tools/native-spike/Cargo.lock` were removed; no crate-local `target/` remains.

## R3-001 Atomic Restore Correction

- Replaced cleanup's marker-read/restore sequence with one `CapturePort::restore_snapshot_if_marker` operation.
- The port result distinguishes restored, changed-marker preservation, and unavailable-proof preservation; the mock applies a queued competing write inside that operation before comparing markers.
- RED: focused boundary test exited 101 with missing mock-boundary control. GREEN: formatter exit 0, workflow tests 12 passed, full crate 14 passed.
- Correction delta from the pre-correction working tree: 44 additions, 1 deletion in source/tests; this note adds 7 lines, for 52 authored changed lines, within the 80-line correction budget.

## Viability Faults Slice

- Delivery: feature-branch-chain child `feat/nitido-05-viability-faults` targeting `feat/nitido-04-marker-restore`.
- Boundary: mocked snapshot/marker/conditional-restore fault modelling and redacted viability records only; no OS adapter, focus/overlay, proxy, authentication, or release behavior.
- Preservation outcomes remain distinct: `PreservedDifferentMarker` is safe preservation of a later write, `PreservedNoMarkerProof` is unavailable marker authority, and `PreservedOperationalFault` is a restore write fault. Neither unavailable proof nor an operational fault overwrites the current clipboard.
- Viability records contain only a `ViabilityFailure` enum (`SnapshotProofUnavailable`, `MarkerProofUnavailable`, `RestoreProofUnavailable`, or `RestoreWriteFault`); they contain no selected/generated text or credentials.

## Viability Faults RED-to-GREEN Evidence

| Phase | Command / scenario | Exact result |
|---|---|---|
| RED | `$env:CARGO_TARGET_DIR='C:\Users\Windows\AppData\Local\Temp\opencode\nitido-05-viability-faults-red'; & "C:\Users\Windows\.cargo\bin\cargo.exe" test --manifest-path "tools/native-spike/Cargo.toml" workflow_test` after adding fault tests and before production changes | Exit 101; `E0432`/`E0599` for missing viability mapping APIs, fault controls, and operational-fault cleanup decision. |
| GREEN format | `& "C:\Users\Windows\.cargo\bin\cargo.exe" fmt --manifest-path "tools/native-spike/Cargo.toml" -- --check` | Exit 0 after formatting. |
| GREEN focused | `$env:CARGO_TARGET_DIR='C:\Users\Windows\AppData\Local\Temp\opencode\nitido-05-viability-faults-green'; & "C:\Users\Windows\.cargo\bin\cargo.exe" test --manifest-path "tools/native-spike/Cargo.toml" workflow_test` | Exit 0; 15 passed, 0 failed, 2 filtered out. |
| GREEN full crate | `& "C:\Users\Windows\.cargo\bin\cargo.exe" test --manifest-path "tools/native-spike/Cargo.toml"` | Exit 0; 17 unit tests passed, 0 failed; 0 doc-tests passed. |

## Viability Faults Work Unit Evidence

| Evidence | Result |
|---|---|
| Focused test command and exact result | `workflow_test` with external target — exit 0; 15 passed, 0 failed, 2 filtered out. Tests cover restore write fault, snapshot/marker proof faults, redacted viability records, and existing marker race/restore guards. |
| Runtime harness command/scenario and exact result | Deterministic `MockCapturePort` clipboard harness — exit 0. It proves a restore write fault leaves the temporary clipboard unchanged, unavailable proofs produce no payload-bearing record, and a later marker remains a separate safe-preservation outcome. Native OS runtime is N/A because adapters are out of scope. |
| Rollback boundary | Revert the viability-fault additions in `tools/native-spike/src/ports.rs`, `tools/native-spike/src/workflow.rs`, `tools/native-spike/src/workflow_test.rs`, and this section. Earlier attribution, quiescence, and atomic marker-restoration behavior remains intact. |

## Updated Partial Task Progress

- [ ] 1.3 Partial: deterministic restore write fault, snapshot proof failure, marker proof failure, redacted viability receipt, and existing race/restore behaviors are green. Remaining: platform ambiguous evidence, safe attributed late drainage, and focus theft.
- [ ] 1.4 Partial: explicit port faults fail closed and map to deterministic viability failures without clipboard overwrite or payload retention. Remaining: tokenized platform adapters, guarded late drainage, focus behavior, and real-app viability evidence.

## Viability Faults Review Budget and Cleanup

- Current child candidate relative to `feat/nitido-04-marker-restore`: 141 additions plus 4 deletions in source/tests before this progress entry; 145 authored changed lines, within the 350-line target and 400-line hard limit.
- Cargo used `CARGO_TARGET_DIR=C:\Users\Windows\AppData\Local\Temp\opencode\nitido-05-viability-faults-{red,green}`. Both external targets, regenerated `tools/native-spike/Cargo.lock`, and any crate-local target were removed.

## Late Drainage Slice

- Delivery: feature-branch-chain child `feat/nitido-06-late-drainage` targeting `feat/nitido-05-viability-faults` (`9e9b679`).
- Boundary: deterministic guarded drainage after poll expiry only. When immediate quiescence is unavailable, exactly one late receipt may close the operation only when its operation/source evidence is positive and its observed marker remains current.
- Fail-closed behavior: `LateCompletionDrained` carries no text and cannot become `Accepted`, proxy input, replacement input, or a viability record. Missing proof remains `QuiescenceUnavailable`; ambiguous, foreign, operation-mismatched, source-mismatched, or marker-mismatched first late receipts yield `LateDrainRejected` and leave a later receipt unread.
- Task state: 1.3 and 1.4 remain unchecked because platform adapters, focus/overlay proof, and real-app viability evidence remain incomplete.

## Late Drainage RED-to-GREEN Evidence

| Phase | Command / scenario | Exact result |
|---|---|---|
| RED | `$env:CARGO_TARGET_DIR='C:\Users\Windows\AppData\Local\Temp\opencode\nitido-06-late-drainage-red'; & "C:\Users\Windows\.cargo\bin\cargo.exe" test --manifest-path "tools/native-spike/Cargo.toml" workflow_test` after writing tests and before production changes | Exit 101; `E0599` because `LateCompletionDrained` and `LateDrainRejected` did not exist. |
| GREEN format | `& "C:\Users\Windows\.cargo\bin\cargo.exe" fmt --manifest-path "tools/native-spike/Cargo.toml" -- --check` | Exit 0. |
| GREEN focused | `$env:CARGO_TARGET_DIR='C:\Users\Windows\AppData\Local\Temp\opencode\nitido-06-late-drainage-green'; & "C:\Users\Windows\.cargo\bin\cargo.exe" test --manifest-path "tools/native-spike/Cargo.toml" workflow_test` | Exit 0; 17 passed, 0 failed, 2 filtered out. |
| GREEN full crate | `$env:CARGO_TARGET_DIR='C:\Users\Windows\AppData\Local\Temp\opencode\nitido-06-late-drainage-full'; & "C:\Users\Windows\.cargo\bin\cargo.exe" test --manifest-path "tools/native-spike/Cargo.toml"` | Exit 0; 19 unit tests passed, 0 failed; 0 doc-tests passed. |

## Late Drainage Work Unit Evidence

| Evidence | Result |
|---|---|
| Focused test command and exact result | `workflow_test` with an external target — exit 0; 17 passed, 0 failed, 2 filtered out. It proves attributed late drain returns a no-text terminal outcome and ambiguous/foreign first late receipts cannot be skipped for a later valid receipt. |
| Runtime harness command/scenario and exact result | Deterministic `MockCapturePort` late-receipt queue — exit 0. The marker guard, operation/source attribution, one-receipt terminal boundary, and no-text outcome are exercised. Native OS runtime is N/A because adapters are excluded. |
| Rollback boundary | Revert late-drainage additions in `tools/native-spike/src/workflow.rs`, `tools/native-spike/src/workflow_test.rs`, and this section. Earlier attribution, quiescence, marker restoration, and viability-fault behavior remains intact. |

## Updated Partial Task Progress

- [ ] 1.3 Partial: adds deterministic safe late drain and ambiguous/foreign first-late-receipt tests. Remaining: platform ambiguous evidence and focus theft.
- [ ] 1.4 Partial: guarded late drainage closes only positively attributed same-operation/source receipts under a current-marker guard without returning their text. Remaining: tokenized platform adapters, focus behavior, and real-app viability evidence.

## Late Drainage Review Budget and Cleanup

- Current child candidate relative to `feat/nitido-05-viability-faults`: source/tests are 92 additions plus 1 deletion; below the 350-line target and 400-line hard limit. Full working diff including this progress entry is 126 additions plus 1 deletion.
- Cargo used `CARGO_TARGET_DIR=C:\Users\Windows\AppData\Local\Temp\opencode\nitido-06-late-drainage-{red,green,full}`. All external targets, regenerated `tools/native-spike/Cargo.lock`, and any crate-local `target/` were removed.

## Focus Authority Guard Slice

- Delivery: feature-branch-chain child `feat/nitido-07-focus-guard` targeting clean parent `feat/nitido-06-late-drainage` at `3eedb16` (PR #8).
- Boundary: deterministic mock focus authority, non-activating overlay/key action, and replacement-dispatch contract only. A receipt names the source application; source identity must match both before the action and immediately before mocked replacement dispatch.
- Fail-closed behavior: stolen or changed focus (a non-matching source receipt), unavailable proof, or any non-matching verification returns `FocusNotRetained`. That decision has no promoted text and sends no replacement request.
- Task state: 1.3, 1.4, and 1.5 remain unchecked. This slice is mock-contract evidence only; it does not claim macOS/Windows focus behavior, implement native windows/adapters, or complete the overlay/key harness.

## Focus Authority RED-to-GREEN Evidence

| Phase | Command / scenario | Exact result |
|---|---|---|
| RED | `$env:CARGO_TARGET_DIR='C:\Users\Windows\AppData\Local\Temp\opencode\nitido-07-focus-guard-red'; & "C:\Users\Windows\.cargo\bin\cargo.exe" test --manifest-path "tools/native-spike/Cargo.toml" workflow_test` after tests and before production changes | Exit 101; `E0432` for missing focus receipts, mock focus/replacement ports, non-activating action, replacement decision, and dispatch workflow. |
| GREEN format | `& "C:\Users\Windows\.cargo\bin\cargo.exe" fmt --manifest-path "tools/native-spike/Cargo.toml" -- --check` | Exit 0. |
| GREEN focused | `$env:CARGO_TARGET_DIR='C:\Users\Windows\AppData\Local\Temp\opencode\nitido-07-focus-guard-green'; & "C:\Users\Windows\.cargo\bin\cargo.exe" test --manifest-path "tools/native-spike/Cargo.toml" workflow_test` | Exit 0; 20 passed, 0 failed, 2 filtered out. |
| GREEN full crate | `$env:CARGO_TARGET_DIR='C:\Users\Windows\AppData\Local\Temp\opencode\nitido-07-focus-guard-full'; & "C:\Users\Windows\.cargo\bin\cargo.exe" test --manifest-path "tools/native-spike/Cargo.toml"` | Exit 0; 22 unit tests passed, 0 failed; 0 doc-tests passed. |

## Focus Authority Work Unit Evidence

| Evidence | Result |
|---|---|
| Focused test command and exact result | External-target `workflow_test` exit 0; 20 passed, 0 failed, 2 filtered out. It covers retained source focus, source theft/change before or after the non-activating action, unavailable proof, and zero replacement requests on every failure. |
| Runtime harness command/scenario and exact result | Deterministic `MockFocusAuthority` plus `MockReplacementPort`, exit 0. It models source-identity receipts before overlay/key flow and before dispatch. Native OS runtime is N/A because adapters/windows are explicitly excluded. |
| Rollback boundary | Revert focus-contract additions in `tools/native-spike/src/ports.rs`, `tools/native-spike/src/workflow.rs`, `tools/native-spike/src/workflow_test.rs`, and this section. Previous capture, cleanup, viability, and late-drainage guards remain intact. |

## Updated Partial Task Progress

- [ ] 1.3 Partial: deterministic focus-retained, focus-theft/change, and unavailable-focus-proof cases are green alongside all earlier capture/cleanup cases. Remaining: platform ambiguous evidence and full task definition.
- [ ] 1.4 Partial: replacement dispatch now requires matching mock source-focus proof before overlay/key flow and immediately before dispatch. Remaining: tokenized platform adapters, real focus behavior, and real-app viability evidence.
- [ ] 1.5 Partial: a non-activating mock action contract exists only; macOS pre-created window and Windows overlay focus behavior remain unimplemented and unproven.

## Focus Authority Review Budget and Cleanup

- Current child candidate relative to `feat/nitido-06-late-drainage`: source/tests are 196 additions plus 5 deletions before progress metadata; within the <=350 target and 400-line hard limit.
- Cargo used unique external `nitido-07-focus-guard-{red,green,full}` targets. All external targets, regenerated `tools/native-spike/Cargo.lock`, and any crate-local `target/` were removed.

## Platform Evidence Rejection Slice

- Delivery: feature-branch-chain child follow-up to `feat/nitido-07-focus-guard`; no branch or PR was created in apply.
- Boundary: deterministic proof that raw macOS audit-token and Windows process-handle evidence cannot promote captured text before an OS-specific adapter validates it against the dispatched source and operation.
- Fail-closed behavior: each unverified platform receipt returns `Rejected`; no text is accepted and no later workflow boundary can use it for a proxy or replacement action.
- Task state: 1.3 and 1.4 remain unchecked. This closes the remaining deterministic raw-platform-evidence rejection coverage, but it does not implement native macOS/Windows adapters or establish real-app viability evidence.

## Platform Evidence Verification

| Evidence | Command / scenario | Exact result |
|---|---|---|
| Format | `cargo fmt --manifest-path "tools/native-spike/Cargo.toml" -- --check` | Exit 0. |
| Focused test | `cargo test --manifest-path "tools/native-spike/Cargo.toml" rejects_unverified_macos_and_windows_receipts_until_a_platform_adapter_validates_them` | Exit 0; 1 passed, 0 failed, 22 filtered out. |
| Regression | `cargo test --manifest-path "tools/native-spike/Cargo.toml"` | Exit 0; 23 unit tests passed, 0 failed; 0 doc-tests passed. |

## Platform Evidence Work Unit Evidence

| Evidence | Result |
|---|---|
| Focused test command and exact result | External-target focused Cargo test exited 0; 1 test passed, 0 failed, 22 filtered out. |
| Runtime harness command/scenario and exact result | Deterministic `MockCapturePort` capture scenario exited 0; raw `PlatformEvidence::Macos` and `PlatformEvidence::Windows` receipts both return `Rejected`. Native OS runtime is N/A because no platform adapter or supported OS device harness was introduced. |
| Rollback boundary | Revert the platform-evidence test in `tools/native-spike/src/workflow_test.rs` and this section. Existing capture guards and all prior work units remain intact. |

## Updated Partial Task Progress

- [ ] 1.3 Partial: all listed deterministic safety cases now include raw macOS/Windows evidence rejection. The task remains open pending the complete task definition and real platform evidence.
- [ ] 1.4 Partial: the existing mock-only acceptance gate is explicitly proven to reject raw platform evidence. Tokenized native adapters and real-app viability evidence remain unimplemented.

## Platform Evidence Review Budget and Cleanup

- Current work-unit source/test change: 28 additions, 0 deletions; well below the 400-line hard limit.
- Cargo used `CARGO_TARGET_DIR=C:\Users\Windows\AppData\Local\Temp\opencode\nitido-08-platform-evidence`. Generated crate-local `Cargo.lock` and `target/` artifacts are removed before handoff.

## Windows Viability Probe Slice

- Delivery: feature-branch-chain child `feat/nitido-09-windows-viability-probe` targeting `feat/nitido-08-platform-evidence` at `85de57c3e6a1c4e4df7c1ae61649558b5ebb690f` (PR #10 parent).
- Boundary: a Windows-only, read-only probe observes the foreground window identity and clipboard sequence number through `user32`. It does not dispatch Copy, open/read/write the clipboard, create a `CaptureReceipt`, or expose payload text.
- Fail-closed behavior: public observations always return `WindowsViabilityOutcome::Inconclusive` with `AttributionAuthority::Unavailable`; the result cannot be promoted into capture, proxy, or replacement authority.
- Task state: task 1.3 is complete because all listed deterministic safety cases now pass, including raw platform-evidence rejection and the probe's no-accepted-state contract. Task 1.4 remains unchecked: there is no tokenized native capture adapter or real attributed capture evidence.

## Windows Viability Probe Evidence

| Evidence | Command / scenario | Exact result |
|---|---|---|
| RED | External-target `cargo test --manifest-path 'tools/native-spike/Cargo.toml' windows_viability_test` before the module existed | Exit 101; `E0583` because `windows_viability` was absent. |
| Format | `cargo fmt --manifest-path 'tools/native-spike/Cargo.toml' -- --check` | Exit 0. |
| Focused test | External-target `cargo test --manifest-path 'tools/native-spike/Cargo.toml' windows_viability_test` | Exit 0; 2 passed, 0 failed, 23 filtered out. |
| Full regression | External-target `cargo test --manifest-path 'tools/native-spike/Cargo.toml'` | Exit 0; 25 unit tests passed, 0 failed; 0 binary tests and 0 doc-tests passed. |
| Runtime harness | External-target `cargo run --manifest-path 'tools/native-spike/Cargo.toml' --bin windows-viability-probe` on Windows | Exit 0; emitted `Inconclusive` with a foreground handle/process ID, clipboard sequence metadata, and `AttributionAuthority::Unavailable`. |

## Windows Viability Probe Work Unit Evidence

| Evidence | Result |
|---|---|
| Focused test command and exact result | `$env:CARGO_TARGET_DIR='C:\\Users\\Windows\\AppData\\Local\\Temp\\opencode\\nitido-09-windows-viability-probe-green'; & 'C:\\Users\\Windows\\.cargo\\bin\\cargo.exe' test --manifest-path 'tools/native-spike/Cargo.toml' windows_viability_test` — exit 0; 2 passed, 0 failed, 23 filtered out. |
| Runtime harness command/scenario and exact result | Same external target with `cargo run --manifest-path 'tools/native-spike/Cargo.toml' --bin windows-viability-probe` — exit 0. The real Windows `user32` calls read only foreground-window/process and clipboard sequence metadata; output was inconclusive/fail-closed and contained no clipboard payload. |
| Rollback boundary | Revert `tools/native-spike/Cargo.toml`, `src/lib.rs`, `src/windows_viability.rs`, `src/windows_viability_test.rs`, `src/bin/windows_viability_probe.rs`, the 1.3 checkbox, and this section. Earlier capture guards remain. |

## Windows Viability Probe Review Budget and Cleanup

- Authored change relative to `85de57c3e6a1c4e4df7c1ae61649558b5ebb690f`: 181 additions + 1 deletion = 182 lines, below the <=350 target and 400-line hard limit.
- Cargo used only `CARGO_TARGET_DIR=C:\Users\Windows\AppData\Local\Temp\opencode\nitido-09-windows-viability-probe-{red,green}`. The external targets and generated crate-local `Cargo.lock` were removed; no crate-local `target/` remains.
- Exclusions: no capture adapter, Copy dispatch, clipboard payload access, platform receipt acceptance, proxy/replacement integration, real-app five-application evidence, macOS implementation, commit, push, or PR mutation.

## Current Task State

- [x] 1.3 Deterministic workflow safety cases, including the fail-closed Windows probe contract.
- [ ] 1.4 Partial: existing mock guards and the read-only probe do not establish tokenized platform attribution or real-app viability evidence.

## Unit 01 Windows UIA (Complete)

- Production gate preserves source/focus PID agreement, binds harness reads to `Child::id()`, then uses owned process/token handles to reject access failures, protected processes, elevation, and non-medium integrity before secure/pattern/selection/`GetText`; post-read source/focus/provider/target/range and exact transient text must all match.
- Verification exits 0: format check; focused `windows_uia_test` (3 passed); full locked suite (28 passed); locked all-targets check; prohibited API scan; `git diff --check`.
- Rust-owned WPF fixture synchronized on private `READY`: `owned_target=true standard_integrity=true read_accepted=true read_stable=true internal_fixture_match=true write_capability=UnavailableNonAtomic target_unchanged=true prohibited_path=false payload_emitted=false`; child is killed/waited on success or error.
- Authored candidate is 398 changed lines excluding generated `Cargo.lock`, within the hard 400-line limit. Receipt is payload-free/non-writable; no clipboard, injection, OCR, capture, monitoring, or persistence path exists. Rollback: `Cargo.toml`, `Cargo.lock`, `src/lib.rs`, `src/direct/windows_uia*.rs`, `src/direct/mod.rs`, `src/bin/windows_uia_harness.rs`, and these Unit 01 entries.
