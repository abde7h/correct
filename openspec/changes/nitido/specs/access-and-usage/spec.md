# Access and Usage Specification

## Purpose

Define access, entitlement, quota, and subscription behavior.

## Requirements

### Requirement: Abstract authenticated access

The service MUST bind protected requests to a valid session without exposing provider credentials. Identity vendor and anonymous Free access remain open decisions.

#### Scenario: Valid session
- GIVEN a client has a valid supported session
- WHEN it requests an entitled transformation
- THEN the service MUST evaluate the request against that session's entitlement and usage

#### Scenario: Invalid session
- GIVEN a request lacks the session required by the adopted access policy
- WHEN it reaches a protected operation
- THEN the service MUST reject it without contacting a provider

### Requirement: Free and Pro entitlements

Free MUST provide exactly 10 corrections per day in corrected mode only, MUST NOT expire, and MUST NOT provide improved mode, tone adjustment, or local history. Pro MUST provide unlimited corrections, improved mode, tone adjustment, and local-only history.

#### Scenario: Tenth Free correction
- GIVEN a Free user has completed nine corrections in the current entitlement day
- WHEN the tenth corrected-mode request succeeds
- THEN the correction MUST be provided
- AND the client MUST show zero corrections remaining for that day

#### Scenario: Pro-only feature requested by Free user
- GIVEN a Free user requests improved mode, tone adjustment, or history
- WHEN entitlement is evaluated
- THEN the feature MUST remain unavailable and the Pro boundary MUST be shown

#### Scenario: Free entitlement does not expire
- GIVEN a user remains on Free across multiple entitlement days
- WHEN a new entitlement day begins
- THEN exactly 10 corrected-mode corrections MUST become available without plan expiry

#### Scenario: Pro entitlement is active
- GIVEN a user has an active Pro entitlement
- WHEN corrected mode, improved mode, tone adjustment, or local history is requested
- THEN each capability MUST be available without a daily limit

### Requirement: Daily quota lifecycle

The proxy MUST be authoritative for Free usage and reset timing. After 10 daily corrections, further corrections MUST show the Spanish limit-reached state until reset or upgrade; the client MUST NOT infer or bypass the reset. Detailed reset and identity policy remain open human or vendor decisions.

#### Scenario: Daily quota is exhausted
- GIVEN the proxy reports no Free usage remaining
- WHEN another corrected-mode request is made
- THEN no provider request MUST be made
- AND the client MUST show the Spanish limit-reached state and available reset information

#### Scenario: Quota resets
- GIVEN the authoritative reset has occurred
- WHEN usage is refreshed
- THEN the renewed allowance MUST be available without reinstalling the client

### Requirement: Pro pricing

Pro MUST cost 7.99 EUR monthly or 69 EUR yearly. Payment provider and detailed billing workflow remain open human or vendor decisions.

#### Scenario: Pro offers are presented
- GIVEN Pro purchase options are available
- WHEN the user views the offers
- THEN monthly Pro MUST be priced at 7.99 EUR
- AND annual Pro MUST be priced at 69 EUR

### Requirement: Tone adjustment

A Pro user MAY request an available tone adjustment. Adjusted output MUST preserve source facts, intended meaning, voice, and the selected formality target; supported tone choices remain a product configuration decision.

#### Scenario: Pro tone adjustment
- GIVEN a Pro user selects an available tone target
- WHEN improved text is generated
- THEN the output MUST follow that target without inventing facts or changing intended meaning

### Requirement: Entitlement failure safety

Offline or indeterminate entitlement state MUST NOT be treated as Pro. The client MUST show an explicit recoverable state and MUST preserve local content.

#### Scenario: Entitlement cannot be verified
- GIVEN current entitlement cannot be established
- WHEN a gated action is requested
- THEN the system MUST not grant the action
- AND it MUST show a recoverable status without deleting local data
