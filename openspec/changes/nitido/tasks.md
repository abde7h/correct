# Tasks: Nitido MVP

## Review Workload Forecast

| Field | Value |
|---|---|
| Estimated changed lines | 3,000–5,000 authored |
| 400-line budget risk | High |
| Chained PRs recommended | Yes |
| Suggested split | 15 feature-branch children |
| Delivery strategy | auto-chain |
| Chain strategy | feature-branch-chain |

Decision needed before apply: No
Chained PRs recommended: Yes
Chain strategy: feature-branch-chain
400-line budget risk: High

Draft/no-merge tracker `feat/nitido` → `main` only. Children target their immediate predecessor; split again before review if authored changes exceed 400 lines. Unit/PR #01 is the only eligible first apply slice.

### Suggested Work Units

| Unit/goal | Child branch → base | Focused test | Runtime harness | Rollback |
|---|---|---|---|---|
| 01 Spike core 1.1–1.4 | `feat/nitido-01-spike-core` → `feat/nitido` | `cargo test -p native-spike` | mocked capture/restore | `tools/native-spike/` |
| 02 Spike proof 1.5–1.V | `feat/nitido-02-spike-proof` → `feat/nitido-01-spike-core` | `cargo test -p native-spike` | five heterogeneous apps, both OSs | spike/evidence |
| 03 Foundations 2.0–2.3 | `feat/nitido-03-foundations` → `feat/nitido-02-spike-proof` | `pnpm test && cargo test` | desktop/proxy fakes | workspaces/contracts |
| 04 Proxy 2.4–2.6 | `feat/nitido-04-proxy` → `feat/nitido-03-foundations` | `pnpm --filter proxy test` | authenticated fake streams | `services/proxy/` |
| 05 Native 2.7–2.8 | `feat/nitido-05-native-workflow` → `feat/nitido-04-proxy` | `cargo test -p desktop` | shortcut→replace, both OSs | `src-tauri/` |
| 06 Circuit 2.9–2.V | `feat/nitido-06-circuit-proof` → `feat/nitido-05-native-workflow` | `pnpm --filter desktop test` | both-OS fake-proxy circuit | overlay/contracts/evidence |
| 07 Galerada 3.1–3.2A | `feat/nitido-07-galerada-results` → `feat/nitido-06-circuit-proof` | `pnpm --filter desktop test` | results keyboard harness | theme/results |
| 08 Capture states 3.3–3.5A | `feat/nitido-08-capture-states` → `feat/nitido-07-galerada-results` | `pnpm --filter desktop test` | both-OS permission/no-selection | overlay/onboarding |
| 09 Request states 3.6–3.8 | `feat/nitido-09-request-states` → `feat/nitido-08-capture-states` | `pnpm --filter desktop test` | offline/limit/too-long fixtures | overlay states |
| 10 Terminal states 3.9–3.12 | `feat/nitido-10-terminal-states` → `feat/nitido-09-request-states` | `pnpm --filter desktop test` | cancel/error/partial fixtures | overlay states |
| 11 Settings 3.13–3.14A | `feat/nitido-11-settings-storage` → `feat/nitido-10-terminal-states` | `pnpm --filter desktop test` | both-OS shortcut/storage faults | settings/storage |
| 12 Lifecycle 3.15–3.V | `feat/nitido-12-lifecycle-history` → `feat/nitido-11-settings-storage` | `pnpm --filter desktop test` | tray/history, both OSs | history/tray/evidence |
| 13 macOS/proxy 4.1,4.1A,4.2 | `feat/nitido-13-macos-release` → `feat/nitido-12-lifecycle-history` | `pnpm --filter proxy test` | N/A: macOS release runner | proxy/release macOS |
| 14 Windows/CI 4.3–4.4 | `feat/nitido-14-windows-ci` → `feat/nitido-13-macos-release` | `pnpm test && cargo test` | Windows standard-user install | Windows/CI |
| 15 Release proof 4.5–4.V | `feat/nitido-15-release-proof` → `feat/nitido-14-windows-ci` | `pnpm test && cargo test` | installed macOS+Windows evidence | release evidence |

## Phase 1: Viability Spike

- [x] 1.1 [S] Create `tools/native-spike/` Cargo tests, mocked ports, and receipt schema.
- [x] 1.2 [S] Parallel `tools/native-spike/evidence/preflight.md`: macOS+Windows devices, five apps/OS, developer accounts/certificates.
- [ ] 1.3 [M] RED `tools/native-spike/src/workflow_test.rs`: stale/invalid fail closed; competing first write, ambiguous attribution, post-final-poll Copy completion, cancellation/quiescence success, unavailable quiescence, existing marker faults, and focus theft are deterministic.
- [ ] 1.4 [L] Implement disposable native ports/guards: tokenized Copy lifecycle returns platform-evidenced source/operation attribution; no unattributed text reaches proxy/replacement; poll expiry waits for quiescence or guarded late drainage. Preserve exact-marker restoration and fail viability on ambiguity/unavailable proof.
- [ ] 1.5 [M] Implement `tools/native-spike/src/` key/overlay harness: macOS pre-created window and Windows overlay retain source focus.
- [ ] 1.6 [L] Record real-app evidence from five heterogeneous apps/OS proving capture attribution, Copy lifecycle/quiescence or late drainage, exact-marker cleanup, and focus/keys; unavailable or ambiguous attribution, quiescence, or marker evidence fails the hard gate.
- [ ] 1.V [S] Record `evidence/phase-1/demo-20s.md` linking both-OS all-pass receipts; it audits, never overrides, 1.6.

## Phase 2: Complete Circuit (blocked by 1.6 all-pass and 1.V; macOS+Windows)

- [ ] 2.0 [M] Create root workspace, `apps/desktop/`, `services/proxy/`, `contracts/` with pinned runnable fake builds/tests.
- [ ] 2.1 [S] Parallel human gate `contracts/decisions.md`: approve LLM/auth/billing/hosting providers, else test adapters.
- [ ] 2.2 [S] Parallel human gate `contracts/decisions.md`: approve identity/reset, input maximum, cache/privacy retention, replacement policy.
- [ ] 2.3 [M] RED `services/proxy/tests/security.test.ts`: invalid session pre-provider; quota pre-cache; redact secrets/history.
- [ ] 2.4 [L] Implement `contracts/`, `services/proxy/` ports, HMAC cache, Free/Pro quota, fake provider.
- [ ] 2.5 [M] RED `services/proxy/tests/streaming.test.ts`: Free corrected-only with no improved provider/event; Pro parallel/partial; cancel; Free tenth/eleventh.
- [ ] 2.6 [L] Implement entitlement-derived proxy streams/cancel, Spanish fidelity, offline/limit/too-long/error events.
- [ ] 2.7 [M] RED `apps/desktop/src-tauri/src/workflow/tests.rs`: stale generation, Escape/new-shortcut abort, completed-only selection.
- [ ] 2.8 [L] Implement `src-tauri/` workflow/capabilities: macOS permission, Windows non-elevation.
- [ ] 2.9 [M] Connect `apps/desktop/src/{overlay,contracts}/` typed events/intents; React ignores stale events, Rust remains authority.
- [ ] 2.10 [M] Prove `tests/{contract,platform/circuit}/` Free shortcut→corrected-only and Pro shortcut→parallel streams→replace, cancel/partial safety, both OSs.
- [ ] 2.V [S] Record `evidence/phase-2/demo-20s.md` with both-OS circuit receipts and no sensitive text.

## Phase 3: Presentable Product (macOS+Windows)

- [ ] 3.1 [S] Parallel human gate `contracts/decisions.md`: approve tone presets and history retention/deletion/size/protection.
- [ ] 3.2 [M] Create `src/styles/theme.css` reducer: Galley tokens, 560px/70%, marks, reduced motion.
- [ ] 3.2A [M] Test/implement `overlay/results/`: completed outputs, proof-mark reasons, Tab changes only visual focus/preview, Enter always accepts corrected, Shift+Enter accepts entitled/available improved, and copy remains under Rust key authority.
- [ ] 3.3 [S] Test/implement `overlay/LoadingState.tsx` skeleton/streaming.
- [ ] 3.4 [S] Test/implement `overlay/NoSelectionState.tsx` Spanish state.
- [ ] 3.5 [S] Test/implement `overlay/PermissionState.tsx`: macOS guide; Windows no elevation.
- [ ] 3.5A [M] Test/implement `onboarding/` first-run permission/shortcut flow without capture, keyboard-accessible on both OSs.
- [ ] 3.6 [S] Test/implement `overlay/OfflineState.tsx`, preserving selection.
- [ ] 3.7 [S] Test/implement `overlay/LimitState.tsx` after Free correction 10.
- [ ] 3.8 [S] Test/implement `overlay/TooLongState.tsx` without submission.
- [ ] 3.9 [S] Test/implement `overlay/CancelledState.tsx` safely.
- [ ] 3.10 [S] Test/implement `overlay/ErrorState.tsx` recoverably.
- [ ] 3.11 [S] Test/implement `overlay/StreamFailureState.tsx`; sibling output remains usable.
- [ ] 3.12 [S] Test/implement `overlay/EntitlementState.tsx`; indeterminate never grants Pro/deletes content.
- [ ] 3.13 [M] Test/implement `settings/ShortcutSettings.tsx`: valid atomic swap on both OSs.
- [ ] 3.13A [S] Test/implement `settings/ShortcutConflictState.tsx`: invalid/conflict retains prior shortcut.
- [ ] 3.14 [M] Implement protected `src-tauri/src/storage/` preferences/session stores; selected text never enters preferences.
- [ ] 3.14A [S] Test/implement `settings/LocalStateError.tsx`; failed writes never report saved.
- [ ] 3.15 [M] Implement `history/` opt-in Pro local history; disabled/cancelled persists nothing; entitlement loss deletes nothing.
- [ ] 3.16 [M] Implement `src-tauri/` tray/settings: close retains service; quit unregisters shortcut.
- [ ] 3.V [S] Record `evidence/phase-3/demo-20s.md` with both-OS states, keyboard, lifecycle receipts.

## Phase 4: Distributable Product (macOS+Windows)

- [ ] 4.1 [S] Parallel human gate `evidence/release/decisions.md`: approve macOS accounts/certificates/notarization and Windows signing policy.
- [ ] 4.1A [L] Deploy `services/proxy/` to approved hosting with validated secrets/TLS/readiness/redaction and tested reversible rollback.
- [ ] 4.2 [L] Add `.github/workflows/release.yml` macOS package/sign/notarize; clean-install and declined-permission receipt.
- [ ] 4.3 [L] Add Windows installer/signing; standard-user lifecycle, shortcut, capture, replacement receipt.
- [ ] 4.4 [M] Add `.github/workflows/ci.yml` rejecting missing both-OS receipts and Linux/mobile targets.
- [ ] 4.5 [L] Record `evidence/release/` both-OS install/reinstall, quit, clipboard/focus, mandatory states.
- [ ] 4.V [S] Record `evidence/release/demo-20s.md` linking approved artifacts and both-OS receipts without sensitive text.
