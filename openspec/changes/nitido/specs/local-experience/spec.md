# Local Experience Specification

## Purpose

Define local settings, shortcut configuration, and private on-device history.

## Requirements

### Requirement: Local settings and global shortcut

The system MUST provide local settings for the global shortcut and supported preferences. A valid shortcut change MUST take effect without reinstalling; a conflicting or invalid shortcut MUST be rejected with an explicit state while the last valid shortcut remains active.

#### Scenario: Shortcut is changed
- GIVEN the user chooses an available valid shortcut
- WHEN the setting is saved
- THEN the new shortcut MUST invoke Nitido globally
- AND the previous shortcut MUST stop invoking it

#### Scenario: Shortcut conflicts
- GIVEN the proposed shortcut is unavailable or invalid
- WHEN the user attempts to save it
- THEN the setting MUST show the conflict and retain the last valid shortcut

### Requirement: Local-only Pro history

For Pro users, accepted transformations MAY be stored as history only on that device. History content MUST NOT be synchronized or stored as server history, and loss of Pro entitlement MUST NOT silently delete existing local entries. Retention, maximum size, export, deletion, and protection-at-rest rules remain open product decisions and MUST be resolved before history ships.

#### Scenario: Accepted result is recorded
- GIVEN an entitled Pro user has enabled history under an approved local policy
- WHEN a transformation is accepted
- THEN its permitted history record MUST be available locally
- AND no server history record MUST be created

#### Scenario: Entitlement changes
- GIVEN local history exists and Pro entitlement becomes unavailable
- WHEN history access is evaluated
- THEN existing entries MUST NOT be silently deleted
- AND access MUST follow the approved entitlement policy

### Requirement: Local state boundaries

Preferences, shortcut configuration, and session or entitlement material MUST be stored locally with protection appropriate to their sensitivity. Selected text and generated outputs MUST NOT be persisted unless the user has enabled an approved history behavior.

#### Scenario: History is disabled
- GIVEN local history is disabled or unavailable
- WHEN a transformation completes or is cancelled
- THEN selected text and outputs MUST NOT remain as local history

#### Scenario: Local state is unavailable
- GIVEN required local state cannot be read or written
- WHEN Nitido starts or a setting changes
- THEN the system MUST show an explicit recoverable error
- AND MUST NOT report an unsaved setting as saved

### Requirement: Settings access lifecycle

Settings MUST be reachable from the tray or menu bar while Nitido runs, including when the overlay is closed.

#### Scenario: Open settings without overlay
- GIVEN Nitido is running and the overlay is closed
- WHEN the user chooses settings from the tray or menu bar
- THEN settings MUST open without invoking text capture

### Requirement: Route-specific local states

The local experience MUST distinguish `SourceBoundDirect`, `UserSupplied`, integration, and `Unavailable` states. Permission guidance MUST NOT imply payload access. Accepted read-only direct, `UserSupplied`, and integration results without validated write authority MUST expose explicit copy-result/manual paste; `Unavailable` MUST expose guidance only because it has no accepted result. `UserHandoff` MUST require its separate action and MUST NOT be presented as source-bound.

#### Scenario: Accepted route lacks write authority
- GIVEN an accepted result came from a read-only direct, user-supplied, or integration route without validated write authority
- WHEN acceptance options are shown
- THEN explicit copy-result/manual paste MUST be available without automatic source mutation

#### Scenario: Permission denial is unavailable
- GIVEN required Accessibility permission is denied
- WHEN the local state is rendered
- THEN guidance MUST identify `Unavailable` without result-copy controls or retained payload
