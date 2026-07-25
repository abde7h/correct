# Desktop Release Specification

## Purpose

Define release evidence for supported macOS and Windows desktop artifacts.

## Requirements

### Requirement: macOS release readiness

The macOS MVP MUST be distributed directly as a signed and notarized artifact, MUST preserve menu-bar lifecycle and the native text workflow after installation, and MUST present Accessibility as an opt-in permission with guidance.

#### Scenario: Clean macOS installation
- GIVEN a supported macOS device without an existing installation
- WHEN the release artifact is installed and launched
- THEN signature and notarization checks MUST pass
- AND permission guidance and menu-bar lifecycle MUST be usable

#### Scenario: Permission is declined
- GIVEN the user declines required accessibility permission
- WHEN the shortcut is invoked
- THEN acquisition MUST return `Unavailable` with guidance
- AND no payload, source text, or clipboard value MUST be accessed or modified

### Requirement: Windows release readiness

The Windows release MUST provide an installable artifact that works without elevation during normal use and classifies elevated targets as `Unavailable`. Automatic replacement MUST be conditional on validated writable direct/integration authority; universal replacement is not required. A documented product decision on code signing MUST exist before release; if signing is required, the artifact MUST validate as signed.

#### Scenario: Standard-user installation validation
- GIVEN a supported Windows device and the release installer
- WHEN installation and normal workflow validation complete
- THEN installed lifecycle and shortcut operation MUST work without elevated runtime privileges
- AND direct acquisition MUST work where supported
- AND automatic replacement MUST occur only through validated writable routes
- AND other accepted routes MUST expose explicit copy-result/manual paste

#### Scenario: Signing decision is unresolved
- GIVEN no approved Windows signing decision exists
- WHEN release readiness is evaluated
- THEN the Windows release MUST NOT be declared ready

### Requirement: Cross-platform release evidence

Release readiness MUST include route-aware evidence for five heterogeneous applications per OS. At least two per OS MUST pass stable `SourceBoundDirect`; all others MUST be honest `UserSupplied` passes where supported or `Unavailable`. Deferred integrations MUST NOT contribute. Installation, launch, update/reinstall, explicit quit, shortcut cleanup, non-focus-stealing overlay behavior, and mandatory states MUST also pass.

#### Scenario: Direct-route minimum is satisfied
- GIVEN route-aware evidence for five heterogeneous applications per OS
- WHEN at least two per OS pass stable `SourceBoundDirect`
- THEN remaining applications MUST be `UserSupplied` where supported or `Unavailable`
- AND deferred integration evidence MUST NOT count

#### Scenario: One platform lacks evidence
- GIVEN either supported OS lacks any required release evidence
- WHEN the release candidate is evaluated
- THEN the release MUST fail readiness

#### Scenario: Mandatory states are validated
- GIVEN installed release candidates on both supported OSs
- WHEN loading, unavailable, offline, limit-reached, too-long, and permission-missing conditions are exercised where applicable
- THEN each MUST present its explicit state without corrupting source text or clipboard

### Requirement: Distribution scope

Distribution MUST target macOS and Windows only. Linux, mobile, and selection of installer, identity, billing, hosting, analytics, crash-reporting, database, or model vendors MUST remain outside this change.

#### Scenario: Unsupported target requested
- GIVEN a Linux or mobile package is requested from this release scope
- WHEN scope is evaluated
- THEN the package MUST be excluded from the release
