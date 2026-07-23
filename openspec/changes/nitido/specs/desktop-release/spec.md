# Desktop Release Specification

## Purpose

Define release evidence for supported macOS and Windows desktop artifacts.

## Requirements

### Requirement: macOS release readiness

The macOS artifact MUST be signed and notarized for supported macOS versions, MUST preserve menu-bar lifecycle and the native text workflow after installation, and MUST include accessibility-permission guidance.

#### Scenario: Clean macOS installation
- GIVEN a supported macOS device without an existing installation
- WHEN the release artifact is installed and launched
- THEN signature and notarization checks MUST pass
- AND permission guidance and menu-bar lifecycle MUST be usable

#### Scenario: Permission is declined
- GIVEN the user declines required accessibility permission
- WHEN the shortcut is invoked
- THEN the guided permission-missing state MUST appear without modifying text or clipboard

### Requirement: Windows release readiness

The Windows release MUST provide an installable artifact that works without elevation during normal use. A documented product decision on code signing MUST exist before release; if signing is required by that decision, the released artifact MUST validate as signed. No installer or certificate vendor is specified.

#### Scenario: Standard-user installation validation
- GIVEN a supported Windows device and the release installer
- WHEN installation and normal workflow validation complete
- THEN installed lifecycle, shortcut, capture, and replacement MUST work without elevated runtime privileges

#### Scenario: Signing decision is unresolved
- GIVEN no approved Windows signing decision exists
- WHEN release readiness is evaluated
- THEN the Windows release MUST NOT be declared ready

### Requirement: Cross-platform release evidence

Release readiness MUST include passing evidence on both supported operating systems for installation, launch, update or reinstall behavior, explicit quit, shortcut registration cleanup, clipboard preservation, non-focus-stealing overlay behavior, and mandatory user states.

#### Scenario: One platform lacks evidence
- GIVEN either supported OS lacks any required release evidence
- WHEN the release candidate is evaluated
- THEN the release MUST fail readiness

#### Scenario: Mandatory states are validated
- GIVEN installed release candidates on both supported OSs
- WHEN loading, no-selection, offline, limit-reached, too-long, and permission-missing conditions are exercised where applicable
- THEN each MUST present its explicit state without corrupting source text or clipboard

### Requirement: Distribution scope

Distribution MUST target macOS and Windows only. Linux, mobile, and selection of installer, identity, billing, hosting, analytics, crash-reporting, database, or model vendors MUST remain outside this change.

#### Scenario: Unsupported target requested
- GIVEN a Linux or mobile package is requested from this release scope
- WHEN scope is evaluated
- THEN the package MUST be excluded from the release
