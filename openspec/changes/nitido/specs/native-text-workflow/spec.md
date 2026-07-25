# Native Text Workflow Specification

## Purpose

Define the cross-platform selection, replacement, permission, overlay, and lifecycle contract.

## Requirements

### Requirement: Route-aware Phase-1 viability gate

Phase 1 MUST classify each invocation as `SourceBoundDirect`, `CooperatingIntegration`, `UserSupplied`, or `Unavailable`. Evidence MUST cover five heterogeneous applications per OS; at least two per OS MUST pass stable `SourceBoundDirect`. Remaining apps MAY pass as `UserSupplied` where supported or MUST remain `Unavailable`. Deferred integrations MUST NOT contribute. Historical synthetic-Copy, quiescence, drainage, and marker evidence MUST NOT authorize acceptance.

#### Scenario: Two-of-five viability passes
- GIVEN route-aware evidence for five heterogeneous applications on each OS
- WHEN at least two applications per OS pass stable `SourceBoundDirect`
- THEN remaining applications MUST be honest `UserSupplied` passes or `Unavailable`
- AND the direct-route portion of the gate MAY pass

#### Scenario: Direct minimum is missed
- GIVEN fewer than two applications on either OS pass stable `SourceBoundDirect`
- WHEN viability is evaluated
- THEN the gate MUST fail regardless of handoff or integration coverage

### Requirement: Source-bound direct acquisition

`DirectAccessibility` MUST use Windows UI Automation or macOS Accessibility and MUST NOT read the clipboard. Before payload access it MUST validate source, provider, and focus and establish the original selection target binding; it MUST read through that provider and immediately revalidate all of them. Accepted authority MUST bind that target using a provider-specific stable selected-range, anchor, or mutation handle plus revision/version evidence where supported. An unstable or unprovable result MUST be discarded as `Unavailable`.

#### Scenario: Original selection is bound
- GIVEN a focused provider exposes a stable selection target
- WHEN pre-read and immediate post-read source, provider, focus, target, and available revision evidence agree
- THEN the payload MUST be `SourceBoundDirect`
- AND its authority MUST identify the original selection target

#### Scenario: Provider fails after read
- GIVEN a provider has accessed candidate payload
- WHEN post-read provider, source, focus, target, or revision validation fails
- THEN the payload MUST be discarded without transformation, logging, persistence, or implicit clipboard access

### Requirement: Explicit user handoff

After direct acquisition is unavailable, Nitido MAY present `UserHandoff` instructions but MUST NOT read the clipboard until a fresh second explicit user action. Accepted text MUST remain `UserSupplied` with source `Unknown`; it MUST NOT gain source-bound or replacement authority.

#### Scenario: Handoff is authorized
- GIVEN direct acquisition is unavailable and handoff instructions are visible
- WHEN the user performs the separate action within its validity window
- THEN Nitido MAY read the supplied clipboard text as `UserSupplied` with source `Unknown`

#### Scenario: Handoff is absent or stale
- GIVEN the second action is absent, expired, or belongs to another invocation
- WHEN continuation is evaluated
- THEN no clipboard payload MUST be read or transformed

### Requirement: Cooperating integration trust

An optional integration MUST use an authenticated operation-bound envelope naming its host, provider, original target, payload, freshness, and capabilities. Invalid evidence MUST be rejected and discarded. Microsoft Word and Google Docs in Chromium integrations MUST remain deferred until after viability and MUST NOT contribute to the gate.

#### Scenario: Plugin evidence is replayed
- GIVEN an integration envelope is stale, replayed, untrusted, or misbound
- WHEN authenticity and operation binding are validated
- THEN the result MUST be `Unavailable` and its payload MUST be discarded

### Requirement: Original-target replacement and explicit fallback

Acquisition authority MUST retain the original target binding and exact acquired content only transiently in memory and MUST NOT log or persist either one or any payload-derived proof. Automatic replacement MUST use only a writable `SourceBoundDirect` or valid integration route and, immediately before mutation, MUST validate BOTH the original source, focus, provider, target, and write-capability binding and unchanged target content, proven by either a provider revision/version token showing no intervening change or a fresh read of that same bound target through the same provider that exactly matches the originally acquired content. Text equality without the same original target binding MUST NOT authorize mutation. If neither unchanged-content proof is available or the content differs, Nitido MUST NOT mutate and MUST offer explicit copy-result/manual paste; accepted read-only direct, `UserSupplied`, or integration results without write authority MUST offer the same fallback.

#### Scenario: Original target remains writable
- GIVEN an accepted result retains writable route authority for its original selection target
- WHEN the user accepts and every immediate pre-write validation agrees
- THEN Nitido MAY replace only that originally acquired target through the validated route

#### Scenario: Provider lacks revision support
- GIVEN a writable provider lacks revision/version support and retains the original binding and acquired content transiently
- WHEN a fresh read of that same bound target through the same provider exactly matches the originally acquired content and every binding validation agrees
- THEN Nitido MAY replace only that originally acquired target through the validated route

#### Scenario: Bound target content changes before replacement
- GIVEN the original source, focus, provider, target, and write-capability binding remains valid but the bound target content changed after acquisition
- WHEN no revision token proves no intervening change or a fresh same-provider read differs from the originally acquired content
- THEN Nitido MUST NOT mutate and MUST offer explicit copy-result/manual paste

#### Scenario: Unavailable has no result
- GIVEN acquisition is `Unavailable`
- WHEN the terminal state is presented
- THEN no payload or transformation result MUST be accepted
- AND Nitido MUST NOT promise copy-result/manual paste

### Requirement: Fail-closed permissions and prohibited acquisition

Missing or refused macOS Accessibility permission, elevated Windows targets, protected or secure fields, unsupported providers, and unstable evidence MUST return `Unavailable` without payload access or retention. MVP MUST NOT use hidden temporary clipboard workflows, continuous monitoring, timing/owner/sequence attribution, OCR, Screen Recording, injection/drivers, or a privileged helper as proof.

#### Scenario: Permission or protection blocks access
- GIVEN permission is missing/refused or the target is elevated, protected, or secure
- WHEN acquisition is invoked
- THEN Nitido MUST explain `Unavailable` without accessing, retaining, or transforming payload

### Requirement: Keyboard-first bounded overlay

The overlay MUST remain fully within the active display work area, MUST enforce a product-defined maximum size, and MUST NOT take focus from the original application. Tab MAY change visual focus or preview between available outputs but MUST NOT change acceptance bindings. Enter MUST always accept corrected output. Shift+Enter MUST accept improved output only when it is available and entitled. Cmd/Ctrl+C MUST copy the visually selected output as an explicit user-authorized clipboard change, and Escape MUST cancel and close. Mouse input MAY provide equivalent actions.

#### Scenario: Enter binding is fixed after Tab
- GIVEN both outputs are available and the original app retains focus
- WHEN the user moves visual focus to improved with Tab and presses Enter
- THEN corrected output MUST be accepted without overlay focus

#### Scenario: Improved output shortcut
- GIVEN improved output is available and entitled while the original app retains focus
- WHEN the user presses Shift+Enter
- THEN improved output MUST be accepted without overlay focus

#### Scenario: Overlay near a display edge
- GIVEN the invocation point is near an active-display boundary
- WHEN the overlay opens or grows
- THEN it MUST remain within the work area and maximum size

### Requirement: Desktop lifecycle

Closing the overlay MUST NOT exit Nitido; the tray or menu-bar control MUST expose reopen/settings and quit actions, while explicit quit MUST unregister the global shortcut.

#### Scenario: Explicit quit
- GIVEN Nitido is running without an open overlay
- WHEN the user chooses quit from the tray or menu bar
- THEN the process MUST exit and the shortcut MUST no longer respond
