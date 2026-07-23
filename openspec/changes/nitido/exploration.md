## Exploration: nitido

### Current State
The project is newly initialized and contains no application source, Tauri scaffold, build system, tests, or established architecture. The binding product brief is internally coherent as a desktop text-transformation workflow, but its core feasibility depends on native platform behavior rather than on the React surface.

The system boundary should be treated as four cooperating areas:

- **Native desktop core (Rust/Tauri)** — global shortcut registration, accessibility/permission checks, cursor and window placement, non-activating overlay behavior, keyboard routing, clipboard capture/replacement/restoration, tray/menu-bar lifecycle, and platform-specific SendInput/accessibility integrations.
- **Frontend overlay (React/TypeScript/Tailwind)** — rendering loading, streaming, selection, error, and limit states; visual design; reduced-motion behavior; and accessible status presentation. It must not own the critical keyboard or focus path.
- **Owned backend proxy** — authentication/entitlements, free/pro limits, request validation, entitlement-derived model calls, parallel dual-output streaming, cancellation, provider credentials, abuse controls, and privacy policy enforcement. API keys remain server-side.
- **Local persistence and distribution** — local Pro history, preferences/shortcut configuration, secure session/entitlement storage, macOS menu-bar packaging and signing/notarization, and Windows tray packaging/code signing.

The mandatory clipboard algorithm is a stateful native transaction: snapshot first; dispatch Copy under a port-owned operation token; require a platform-evidenced receipt binding the observed write to that operation and intended source application before text can reach proxy/replacement. A write marker proves ordering, not attribution. Poll expiry cannot complete while Copy may still write: the port must prove cancellation/quiescence or drain an attributed late completion under marker guards. Competing/ambiguous writes and unavailable proof preserve current state, block downstream action, and fail viability. Exact-marker restoration, including preservation of later identical content, remains mandatory. Real-app evidence must prove each adapter without assuming a universal OS API.

### Affected Areas
- `openspec/changes/nitido/exploration.md` — this exploration artifact; no existing application files are affected.
- Future Rust/Tauri native boundary — must own clipboard transactions, shortcut registration, permission guidance, window activation/focus rules, keyboard events, and OS-specific input simulation.
- Future React overlay boundary — must consume native events and streamed results without stealing focus or becoming the source of truth for replacement commands.
- Future backend service boundary — must terminate authenticated client requests, proxy model calls, enforce quotas, and prevent provider credentials from reaching the desktop client.
- Future local persistence boundary — must define preferences, local history, session/entitlement state, deletion, and failure behavior without assuming a server history.
- Future packaging/release boundary — must prove menu-bar/tray-only lifecycle, macOS accessibility guidance, macOS signing/notarization, and Windows installer/signing behavior.

### Approaches
1. **Viability-first, phase-gated native spike** — build a disposable Rust/Tauri harness before product architecture: capture and restore selection, replace text, show a non-activating overlay, and route keyboard commands on both operating systems.
   - Pros: attacks the only existential risks first; produces evidence across real applications; prevents expensive UI/backend work from masking platform failure; aligns with the explicit five-application gate.
   - Cons: disposable work has limited reuse; requires access to both macOS and Windows test environments and representative applications; does not validate the AI circuit yet.
   - Effort: Medium

2. **Architecture-first end-to-end skeleton** — establish the Rust/React/backend contracts and a basic overlay before proving native behavior.
   - Pros: exposes streaming, state-machine, entitlement, and integration contracts early; creates a visible vertical slice.
   - Cons: risks encoding incorrect focus/window assumptions; can spend substantial effort before proving capture/replacement; backend and UI results may be invalid if the native path cannot work.
   - Effort: High

### Recommendation
Proceed with Approach 1, but stop if both OSs and five real apps each cannot prove source/operation-attributed capture, Copy cancellation/quiescence or guarded late drainage, exact-marker cleanup, fail-closed ambiguity, focus retention, and native keyboard routing. Only then may broader architecture and backend work proceed.

The brief is sufficiently coherent for proposal. Proposal/design should preserve the closed decisions and separate platform evidence from human/vendor decisions; it should not select an unspecified model provider, billing provider, identity provider, database, or installer technology as if those were requirements.

Genuine architecture-affecting questions to surface rather than invent:

- What account/identity model links a desktop installation to Pro entitlement, and is anonymous Free usage allowed before sign-in?
- What exact local-history policy applies to Pro content: retention, maximum size, deletion/export, and protection at rest?
- What is the maximum input size and what does “process in parts” mean for ordering, context, partial failure, and replacement atomicity?
- What are cancellation semantics once one or both model streams have started, and can a partially streamed result ever be selectable?
- What backend privacy/retention and telemetry rules govern selected text, prompts, outputs, and operational logs?

Account/provider/billing choices can proceed as parallel human decisions if their contracts remain abstract in planning; they are not blockers for the native spike.

### Risks
- **Critical — non-activating overlay:** macOS may activate or focus the window despite nominal focusability settings; the Rust keyboard path and real-app evidence must prove this rather than relying on DOM focus.
- **Critical — clipboard integrity:** marker changes prove order only. Capture requires source/operation attribution; timeout requires cancellation/quiescence or safe attributed late drainage before cleanup. Competing/ambiguous writes are preserved and never sent downstream. Exact-marker restoration still preserves every later write, including identical content; unavailable attribution, quiescence, or marker evidence fails viability.
- **High — cross-application variance:** editors, browsers, Electron apps, terminal-like apps, and native apps may differ in selection, paste, clipboard formats, and accessibility behavior; evidence must cover heterogeneous applications on each OS.
- **High — privacy and secret boundary:** selected text is sensitive; the proxy must be the only provider-credential holder, validate payloads and size limits, redact logs, enforce HTTPS/auth/rate limits, and define retention before production.
- **High — streaming concurrency:** Free requests must request only corrected output; entitled dual-output requests must run corrected and improved in parallel while independently handling timeout, cancellation, offline, usage-limit, and partial-failure states.
- **Medium — entitlement/history coupling:** local history and unlimited/improved access require durable identity and entitlement semantics that are not specified yet.
- **Medium — release readiness:** macOS accessibility guidance, signing, notarization, tray/menu-bar-only behavior, and Windows code signing need platform-specific acceptance criteria and credentials.

### Ready for Proposal
Yes. The orchestrator should create the proposal around the native viability gate, the four-phase sequence, explicit system boundaries, and the open questions above. It should record the non-activating overlay, clipboard transaction, and cross-platform application matrix as high-risk acceptance evidence, while leaving provider/account/billing vendors as explicit parallel human decisions.
