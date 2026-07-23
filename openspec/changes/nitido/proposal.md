# Proposal: Nitido MVP

## Intent

Deliver a keyboard-first macOS/Windows desktop workflow that transforms selected Spanish (Spain) text without exposing provider API keys. Native feasibility is the first hard gate; no product investment proceeds without it.

## Scope

### In Scope
- **Phase 1 — viability spike:** disposable Rust/Tauri v2 harness proves configurable global shortcut, clipboard capture/replacement/restoration, non-focus-stealing overlay, and native keyboard routing in five heterogeneous apps on both OSs.
- **Phase 2 — AI circuit:** React/TypeScript/Tailwind overlay and owned backend proxy provide entitlement-derived streams, parallel correction/improvement for eligible requests, cancellation, limits, and Spanish (Spain) output.
- **Phase 3 — presentable product:** permissions/onboarding, tray/menu-bar lifecycle, settings, local Pro history, entitlement/usage states, errors, and keyboard-first accessibility.
- **Phase 4 — distribution:** signed macOS and Windows releases, including macOS notarization/accessibility guidance and Windows signing/install validation.

### Out of Scope
- Linux, mobile, direct provider access, or client-side API keys.
- Product design, AI, and accounts during the viability spike.
- Selecting LLM, identity, billing, hosting, analytics, crash-reporting, database, or installer vendors.

## Capabilities

### New Capabilities
- `native-text-workflow`: Shortcut, permission guidance, transactional capture/replace, native keyboard routing, non-activating overlay, and tray/menu-bar lifecycle.
- `ai-text-transformation`: Spanish (Spain) correction/improvement via an owned proxy with entitlement-conditional parallel streaming, cancellation, limits, and no client secrets.
- `access-and-usage`: Abstract session, Free/Pro entitlement, and usage-limit contracts without vendor selection.
- `local-experience`: Configurable shortcut, preferences, secure local state, and Pro history lifecycle.
- `desktop-release`: macOS/Windows packaging, signing/notarization, and release validation.

### Modified Capabilities
None; no baseline specs exist.

## Approach

Use Tauri v2 Rust for all OS-critical paths; React only renders native state. Gate Phases 2–4 on real-app evidence from both OSs and five apps each: platform receipts bind capture to the intended source and port-owned Copy operation, timeout proves quiescence or guarded late drainage, exact-marker cleanup preserves later writes, ambiguity fails closed with no downstream text, focus is retained, and native commands work.

## Affected Areas

| Area | Impact | Description |
|---|---|---|
| Future `src-tauri/` | New | Native workflow and platform integrations |
| Future React app | New | Overlay and local UI |
| Future backend | New | Authenticated AI proxy and entitlements |
| Release pipeline | New | Signed desktop distribution |

## Risks

| Risk | Likelihood | Mitigation |
|---|---|---|
| Focus/clipboard variance | High | Cross-app/OS hard gate for source attribution, Copy lifecycle/quiescence, exact-marker restoration, and fail-closed ambiguity |
| Sensitive text/secret exposure | High | Proxy-only credentials; validation, redacted logs, policy |

## Open Questions

- Identity/anonymous-Free model; history retention/protection/deletion; input chunking and replacement atomicity; streaming cancellation/partial-result policy; backend privacy, retention, and telemetry rules.

## Rollback Plan

Do not promote past the spike gate. Disable the shortcut/overlay and revert the signed release; preserve marker-authorized, fail-closed clipboard restoration as a non-negotiable safety invariant.

## Dependencies

- macOS and Windows devices plus representative applications; future vendor decisions remain abstract contracts.

## Success Criteria

- [ ] Phase 1 gate passes on both OSs before downstream construction.
- [ ] MVP delivers Spanish (Spain) transformations via the proxy, with no provider key in the client.
- [ ] Signed macOS and Windows releases meet tray/menu-bar and permission acceptance criteria.
