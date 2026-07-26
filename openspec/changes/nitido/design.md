# Design: Nitido Capability-Routed Selection

## Technical Approach

Rust owns a capability-routed `SelectionAcquirer`. It returns accepted transient input through `DirectAccessibility`, `UserHandoff`, or a deferred `CooperatingIntegration`; otherwise it returns `Unavailable`. React renders route-specific state but never grants acquisition or replacement authority. Historical clipboard spike evidence remains safety evidence only.

## Architecture Decisions

| Decision | Choice and rationale |
|---|---|
| Routing | Select a route before payload access because provider capabilities vary by target. |
| Direct read | Windows UIA/macOS AX use a pre-read/read/immediate-post-read transaction to close source, provider, focus, and target races. |
| Handoff | A fresh armed invocation plus a separate action permits one clipboard read; this preserves honest `UserSupplied`/`Unknown` authority. |
| Integration | Authenticated operation-bound host envelopes are deferred and receive no viability credit. |
| Replacement | The provider adapter conditionally compares and mutates inside one write boundary; non-atomic providers are non-writable and degrade to copy-result/manual paste. |
| Privacy | Payload, original content, binding, and proofs are memory-only and non-loggable; operational evidence is payload-free. |

## Interfaces and Route Behavior

```rust
trait SelectionAcquirer { fn acquire(&mut self, invocation: Invocation) -> AcquisitionOutcome; }
enum Route { DirectAccessibility, UserHandoff, CooperatingIntegration, Unavailable }
enum Authority { SourceBoundDirect, UserSupplied, CooperatingIntegration }
struct Binding { source: SourceId, provider: ProviderId, focus: FocusId,
                 target: TargetHandle, revision: Option<Revision>, writable: bool }
```

| Route | Required behavior |
|---|---|
| `DirectAccessibility` | Capture source/provider/focus/target/write capability before reading; read through UIA/AX; immediately validate the same values and available revision. Purge on mismatch. |
| `UserHandoff` | `Unavailable -> Armed(nonce, expiry) -> HandoffReading` only after a fresh second action. Reject absent, expired, cross-operation, or replayed actions before any clipboard read. |
| `CooperatingIntegration` | Verify peer/allowlist and an authenticated envelope binding version, host/instance, provider, target, operation nonce, expiry, capabilities, and payload. Reject spoof, replay, or mismatch. |
| `Unavailable` | Show reason-specific guidance only; expose no payload, transformation, or result controls. |

Direct transaction:

```text
pre-bind -> provider read -> immediate post-bind validation -> transient accepted payload
     any permission/race/provider failure -> purge -> Unavailable
```

Automatic replacement MUST use an adapter-level conditional compare-and-mutate primitive that, inside one write boundary, revalidates the same original source, focus, provider, target, and write capability, proves unchanged content by an unchanged revision/version token or fresh same-provider read of that bound target matching the transient original content, and mutates only if every condition still holds. Preliminary proof never authorizes a later write; equality from another or unbound target is insufficient. A provider that cannot make proof plus mutation atomic or conditional MUST be treated as non-writable, as MUST read-only direct, handoff, and non-writable integration routes; each exposes explicit copy-result/manual paste only.

## Security, Observability, and Degradation

| Boundary | Fail-closed behavior / evidence |
|---|---|
| Permission and target | Missing/refused AX, elevated Windows, protected/secure field, unsupported/read-only provider, or provider error returns `Unavailable`; Nitido never elevates. |
| Sensitive data | Never log or persist payload, original content, binding/proof, prompt, range, name, or payload hash. Purge rejected or failed values immediately. Accepted transient content and binding/proof may live only through transformation and conditional replacement or manual fallback, then purge on completion, cancellation, or error; zeroize best-effort. |
| Plugin IPC | Authenticate peer and envelope before payload acceptance; nonce/expiry/operation/host/adapter/target binding prevents replay and confused deputy use. |
| Telemetry | Permit opaque operation ID, route, adapter version, reason, duration, and capability class only. |
| Rollback | Disable a faulty adapter/shortcut and degrade to explicit handoff or `Unavailable`; never restore synthetic Copy capture. |

Timing, clipboard owner/sequence, foreground metadata, and text equality alone never grant authority. Hidden temporary clipboard capture, monitoring, OCR/Screen Recording, injection/drivers, and privileged-helper-as-proof are prohibited.

## File Boundaries

| Path | Responsibility |
|---|---|
| `tools/native-spike/src/{capability,direct/windows_uia,direct/macos_ax,handoff,evidence}.rs` | Disposable route contracts and OS evidence |
| `apps/desktop/src-tauri/src/{workflow,ports,platform,integration}/` | Production router, transient authority, adapters, replacement, IPC |
| `apps/desktop/src/{overlay,onboarding,contracts}/` | Guidance, handoff, result, and manual-paste states |
| `services/proxy/`, `contracts/`, `evidence/{phase-1,release}/` | Secure transformations and auditable payload-free receipts |

## Contract Evidence Map

| Binding scenarios | Planned tests and runtime evidence |
|---|---|
| Two-of-five viability passes; Direct minimum is missed | `capability_matrix_test`; five heterogeneous real apps per OS, route/capability receipts |
| Original selection is bound; Provider fails after read; Permission or protection blocks access | UIA/AX RED suites; real selected-text harness with pre/post identity and payload-free receipt |
| Handoff is authorized; Handoff is absent or stale | `handoff_test` arm clock, replay cases, and clipboard-call spy |
| Plugin evidence is replayed | `integration_test` spoof/replay/cross-instance IPC harness |
| Original target remains writable; Provider lacks revision support; Bound target content changes before replacement; Unavailable has no result | `replacement_test` revision and same-provider reread fakes; result-control component checks |
| Enter binding is fixed after Tab; Improved output shortcut; Overlay near a display edge; Explicit quit | Desktop component plus non-activating native-window/lifecycle harness |
| Free corrected-only request; Both streams succeed; One stream fails; Correction completes; Improvement completes | Proxy contract tests and Spanish fidelity evaluation fixtures |
| Device is offline; Input is too long; Client inspection; Transformation does not complete acceptably | Proxy/UI fault tests, traffic inspection, payload/log/persistence spies |
| Valid session; Invalid session; Tenth Free correction; Pro-only feature requested by Free user; Free entitlement does not expire; Pro entitlement is active; Daily quota is exhausted; Quota resets; Pro offers are presented; Pro tone adjustment; Entitlement cannot be verified | Proxy identity/entitlement/quota contract tests and offer/tone component fixtures |
| Shortcut is changed; Shortcut conflicts; Accepted result is recorded; Entitlement changes; History is disabled; Local state is unavailable; Open settings without overlay | Local store/component tests and fault-injected desktop harness |
| Accepted route lacks write authority; Permission denial is unavailable | Route-state component tests with zero implicit clipboard calls |
| Clean macOS installation; Permission is declined; Standard-user installation validation; Signing decision is unresolved | Installed-artifact macOS/Windows receipts and release-policy gate |
| Direct-route minimum is satisfied; One platform lacks evidence; Mandatory states are validated; Unsupported target requested | Release matrix/CI rejection tests and both-OS runtime receipts |

## Rollout and Open Decisions

No migration. Gate production work on at least two of five stable `SourceBoundDirect` apps per OS; deferred Word and Google Docs Chromium integrations never count. Direct macOS distribution is signed/notarized with opt-in Accessibility. Identity, history policy, input limits, telemetry, vendors, and Windows signing remain later product/release decisions and do not block the Windows UIA spike.
