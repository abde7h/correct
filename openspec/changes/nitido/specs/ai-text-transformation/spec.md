# AI Text Transformation Specification

## Purpose

Define safe, concurrent Spanish (Spain) correction and improvement behavior.

## Requirements

### Requirement: Entitlement-derived streamed outputs

The system MUST derive requested output kinds from the validated entitlement. A Free corrected-only request MUST request and stream only corrected output and MUST NOT contact an improved-output provider or emit improved events. When the entitlement permits both outputs, the system MUST request and stream corrected and improved in parallel. The UI MUST show a loading state until a requested useful output or terminal state exists and MUST present each requested stream independently.

#### Scenario: Free corrected-only request
- GIVEN a Free user submits an entitled corrected-mode request
- WHEN transformation begins
- THEN only corrected output MUST be requested and streamed
- AND no improved provider call or improved stream event MUST occur

#### Scenario: Both streams succeed
- GIVEN selected text is submitted with dual-output entitlement
- WHEN transformation begins
- THEN corrected and improved outputs MUST stream independently in parallel
- AND each available output MUST become selectable without waiting for the other

#### Scenario: One stream fails
- GIVEN a dual-output request has one output streaming successfully
- WHEN the other output reaches an error
- THEN the successful output MUST remain usable and the failed output MUST show its state

### Requirement: Corrected output fidelity

Corrected output MUST use Spanish (Spain), correct errors, and preserve vocabulary, style, order, information, and register.

#### Scenario: Correction completes
- GIVEN Spanish text with correctable errors
- WHEN the corrected output completes
- THEN it MUST correct the errors without changing the stated fidelity attributes

### Requirement: Improved output fidelity

Improved output MUST use Spanish (Spain), improve clarity, preserve the author's voice and formality, and MUST NOT invent facts.

#### Scenario: Improvement completes
- GIVEN Spanish text containing factual claims and a recognisable voice
- WHEN the improved output completes
- THEN it MUST improve clarity without changing formality or adding unsupported facts

### Requirement: Mandatory terminal states

The system MUST distinguish offline, limit-reached, too-long, cancellation, and transformation-error states. Input above the product-defined maximum MUST show a Spanish too-long state and MUST NOT be submitted; chunking and partial replacement remain excluded until their policy is specified.

#### Scenario: Device is offline
- GIVEN the device cannot reach the service
- WHEN transformation is requested
- THEN the overlay MUST show the Spanish offline state and preserve the source selection

#### Scenario: Input is too long
- GIVEN selected text exceeds the configured maximum
- WHEN transformation is requested
- THEN the overlay MUST show the Spanish too-long state without submitting it

### Requirement: Owned proxy security and privacy

Provider credentials MUST NOT enter the desktop client. The owned proxy MUST authenticate requests and enforce quota and subscription, but MUST NOT log, cache, or otherwise persist payloads or retain server-side transformation history. Transient payloads MUST be discarded promptly after failure, rejection, cancellation, or completion unless an approved local-history policy applies to an accepted transformation. Provider, identity, billing, hosting, and non-payload telemetry vendors remain unspecified.

#### Scenario: Client inspection
- GIVEN an installed desktop artifact and its runtime traffic
- WHEN credentials and provider calls are inspected
- THEN no provider key or direct provider request MUST be present

#### Scenario: Transformation does not complete acceptably
- GIVEN a request fails, is rejected, or is cancelled after payload access
- WHEN terminal cleanup runs
- THEN prompt and generated payload MUST be discarded without logging or persistence
