# Proposal: Nitido MVP

## Intent

Deliver a keyboard-first macOS/Windows desktop workflow that transforms selected Spanish (Spain) text without exposing provider API keys. Native feasibility is the first hard gate; no product investment proceeds without it.

## Scope

### In Scope
- **Phase 1 — viability spike:** prove capability-routed selection through Windows UI Automation and macOS Accessibility, explicit user handoff, conditional replacement, a non-focus-stealing overlay, and native keyboard routing in five heterogeneous apps per OS.
- **Phase 2 — AI circuit:** React/TypeScript/Tailwind overlay and owned backend proxy provide entitlement-derived streams, parallel correction/improvement for eligible requests, cancellation, limits, and Spanish (Spain) output.
- **Phase 3 — presentable product:** permissions/onboarding, tray/menu-bar lifecycle, settings, local Pro history, entitlement/usage states, errors, and keyboard-first accessibility.
- **Phase 4 — distribution:** signed macOS and Windows releases, including macOS notarization/accessibility guidance and Windows signing/install validation.

### Out of Scope
- Linux, mobile, direct provider access, or client-side API keys.
- Product design, AI, and accounts during the viability spike.
- Selecting LLM, identity, billing, hosting, analytics, crash-reporting, database, or installer vendors.
- Elevated Windows targets, protected or secure fields, OCR, Screen Recording, injection/drivers, continuous monitoring, hidden temporary clipboard capture, timing/owner/sequence attribution, and privileged-helper-as-proof.

## Capabilities

### New Capabilities
- `native-text-workflow`: Accessibility-first acquisition, explicit handoff, target-bound replacement, keyboard routing, overlay, and desktop lifecycle.
- `ai-text-transformation`: Spanish (Spain) correction/improvement via an owned proxy with streaming, cancellation, limits, and payload privacy.
- `access-and-usage`: Abstract session, Free/Pro entitlement, and usage-limit contracts without vendor selection.
- `local-experience`: Configurable shortcut, route-specific states, secure local state, manual fallback, and Pro history lifecycle.
- `desktop-release`: Route-aware macOS/Windows packaging, permissions, signing/notarization, and release validation.

### Modified Capabilities
None; no baseline specs exist.

This transaction revises requirements within the new `native-text-workflow`, `ai-text-transformation`, `local-experience`, and `desktop-release` capabilities. It does not convert them into baseline modifications; `access-and-usage` remains a new, unchanged capability.

## Approach

Use Tauri v2 Rust for OS authority; React renders accessible state. `DirectAccessibility` reads selection only through Windows UIA/macOS AX after source, provider, and focus validation and immediate post-read validation; it never reads the clipboard. Its authority binds the original selected target through provider-specific range/anchor/mutation identity and available revision evidence. `UserHandoff` may read the clipboard only after a second explicit action and remains `UserSupplied` with source `Unknown`. Replace only through a writable direct/integration route after revalidating that original target; otherwise accepted results offer explicit copy-result/manual paste. `Unavailable` has no accepted result.

Gate later phases on five-app evidence per OS with at least two stable `SourceBoundDirect` results per OS. Remaining apps are honest `UserSupplied` where supported or `Unavailable`; deferred Word and Google Docs Chromium integrations do not count. Existing synthetic-Copy, quiescence, drainage, and marker-restoration evidence remains historical only and grants no acquisition or replacement authority.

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
| Provider/permission variance | High | Route-aware five-app evidence and honest fallback states |
| Wrong-target mutation | High | Original-selection binding plus immediate pre-write revalidation |
| Sensitive text/secret exposure | High | Proxy-only credentials; no payload logs; prompt discard |

## Open Questions

- Identity/anonymous-Free model; local-history retention/protection/deletion; input chunking and replacement atomicity; streaming cancellation/partial-result policy; non-payload telemetry and vendor choices.

## Rollback Plan

Do not promote past the spike gate. Disable the shortcut/providers and revert the signed release; retain only explicit copy-result/manual paste and do not restore universal clipboard behavior.

## Dependencies

- macOS and Windows devices plus representative applications; future vendor decisions remain abstract contracts.

## Success Criteria

- [ ] At least two of five apps per OS pass stable `SourceBoundDirect`; every other result is honest `UserSupplied` or `Unavailable`.
- [ ] No clipboard read occurs outside a fresh second-action `UserHandoff`, and no automatic replacement occurs without original-target write authority.
- [ ] MVP delivers Spanish (Spain) transformations via the proxy, with no provider key in the client.
- [ ] Signed macOS and Windows releases meet tray/menu-bar and permission acceptance criteria.
