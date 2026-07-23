# Native Text Workflow Specification

## Purpose

Define the cross-platform selection, replacement, permission, overlay, and lifecycle contract.

## Requirements

### Requirement: Phase-1 viability gate

Downstream product work MUST NOT proceed until macOS and Windows evidence shows successful attributed capture and replacement in five heterogeneous applications per OS, exact-marker-authorized clipboard cleanup on every success, error, timeout, and cancellation path, proven Copy cancellation/quiescence or safe late-completion drainage, no loss of original-app focus, and all required keyboard commands. Unavailable or ambiguous capture attribution, marker authority, or quiescence proof MUST fail this gate.

#### Scenario: Gate passes
- GIVEN evidence from five heterogeneous applications on each supported OS
- WHEN every required path and invariant passes
- THEN the viability gate MUST pass
- AND downstream work MAY proceed

#### Scenario: Any evidence fails
- GIVEN either OS, an application, path, or invariant lacks passing evidence
- WHEN the gate is evaluated
- THEN the gate MUST fail and downstream work MUST NOT proceed

### Requirement: Transactional selection and replacement

Before any capture or replacement clipboard activity, the system MUST snapshot the user's complete clipboard. The native platform port MUST dispatch simulated Copy under a port-owned operation token/lifecycle and return an attributed capture receipt that uses platform-specific evidence to bind the observed write to both that operation and the intended source application. A write marker proves ordering only, never actor or source attribution. No observed clipboard text MAY reach the proxy or replacement workflow unless receipt attribution succeeds.

Competing or ambiguously attributed writes MUST be preserved, classified as `capture_ambiguity`, produce no provider call or replacement, and fail Phase-1 viability when reliable attribution is unavailable. Expiry of the bounded poll window MUST NOT complete capture: the port MUST prove cancellation plus quiescence or safely drain an attributed late completion under marker guards. If neither can be proved, the system MUST preserve the current clipboard, make no proxy or replacement action, surface or record the limitation, and fail Phase-1 viability. Real-application evidence, not a presumed universal OS API, MUST prove each platform adapter.

After an attributed capture write or Nitido replacement write, cleanup MAY restore the snapshot only when the current platform marker exactly equals the recorded post-write marker and all other transaction guards pass. Content equality, hashes, and fingerprints MUST NOT prove that no newer write occurred; they MAY only validate payload integrity or an expected value. A later write MUST change the marker and MUST be preserved even when its content is identical. If marker authority is unavailable or ambiguous, cleanup MUST preserve the current clipboard, surface or record the limitation, and fail Phase-1 viability.

#### Scenario: Selection is replaced
- GIVEN supported text is selected in the original application
- WHEN the user accepts an output
- THEN the selected text MUST be replaced
- AND the original clipboard MUST be restored only if the current marker exactly matches the recorded post-write marker and all other transaction guards pass

#### Scenario: Different marker with different content is preserved
- GIVEN Nitido has placed or observed its temporary value during capture or replacement
- WHEN the user or another application writes different content before cleanup and the platform marker changes
- THEN Nitido MUST NOT restore its snapshot over the newer value
- AND the newer clipboard value MUST remain unchanged

#### Scenario: Different marker with identical content is preserved
- GIVEN Nitido recorded its post-write marker and temporary content
- WHEN a later write places identical content and changes the platform marker
- THEN Nitido MUST NOT restore its snapshot
- AND the later write MUST remain unchanged

#### Scenario: Marker authority is unavailable or ambiguous
- GIVEN capture or replacement reached cleanup
- WHEN the post-write or current marker cannot be obtained or compared reliably, or its meaning is ambiguous
- THEN Nitido MUST preserve the current clipboard and surface or record the cleanup limitation
- AND the Phase-1 viability gate MUST fail

#### Scenario: Competing write precedes the first observed change
- GIVEN simulated Copy is in flight and another actor writes before the first observed marker change
- WHEN the port cannot attribute that write to the operation token and source application
- THEN the competing clipboard value MUST be preserved and classified as `capture_ambiguity`
- AND no observed text MUST reach the proxy or replacement workflow

#### Scenario: Attribution is ambiguous
- GIVEN a changed clipboard marker and text are observed
- WHEN platform evidence cannot bind the write unambiguously to the dispatched Copy and intended source application
- THEN capture MUST fail closed as `capture_ambiguity`
- AND no provider call or replacement MUST occur and Phase-1 viability MUST fail

#### Scenario: Copy completes just after the final poll
- GIVEN the final bounded poll observes no attributed completion while Copy remains in flight
- WHEN the source application completes that operation afterward
- THEN the port MUST attribute and safely drain the late completion under marker guards before the transaction completes
- AND cleanup MUST NOT claim preservation while the operation can still mutate the clipboard

#### Scenario: Cancellation proves quiescence
- GIVEN the bounded poll window expires without an attributed capture
- WHEN the platform port cancels the operation and proves that it is quiescent
- THEN the overlay MUST show an explicit Spanish no-selection message
- AND the original clipboard and application focus MUST remain unchanged

#### Scenario: Quiescence proof is unavailable
- GIVEN Copy may still complete after cancellation or polling ends
- WHEN the platform port cannot prove quiescence or safely drain an attributed late completion
- THEN the current clipboard MUST be preserved and the limitation MUST be surfaced or recorded
- AND no proxy or replacement action MUST occur and Phase-1 viability MUST fail

### Requirement: Platform permissions

On macOS, the system MUST check required accessibility permission and guide the user when it is missing. On Windows, normal operation MUST NOT require elevation.

#### Scenario: macOS permission is missing
- GIVEN required macOS accessibility permission is absent
- WHEN the workflow starts
- THEN a Spanish permission-missing state MUST explain how to grant it
- AND no capture or replacement MUST be attempted

#### Scenario: Windows standard user
- GIVEN Nitido runs as a non-elevated Windows user
- WHEN the workflow is invoked in a supported application
- THEN capture and replacement MUST remain available without elevation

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
