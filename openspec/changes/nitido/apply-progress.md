# Apply Progress: Nitido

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
