# Design: Nitido MVP

## Technical Approach

No application/test stack exists. Phases: (1) Tauri v2/Rust spike; (2) desktop/proxy; (3) product; (4) releases. Phases 2–4 require a passing five-app-per-OS receipt.

## Architecture Decisions

| Decision | Choice | Rejected / rationale |
|---|---|---|
| Native authority | Rust owns shortcut, focus, clipboard, input, placement, keys | DOM needs focus |
| Spike boundary | Disposable crate; only contracts graduate | Avoid experimental reuse |
| Clipboard safety | Source-attributed capture receipt, port-owned Copy lifecycle, and exact-marker cleanup | Marker change cannot identify the writer; bounded polling cannot prove quiescence |
| Service boundary | Proxy with identity, entitlement, quota, provider ports | Direct access leaks keys |
| UI | React/TypeScript/Tailwind renders events | UI workflow splits authority |
| Capabilities | Platform-scoped Tauri files; explicit shortcut permissions | Broad capability increases attack surface |

## Data Flow

`Shortcut → Rust Workflow → CapturePort → Proxy → corrected [∥ improved when entitled] → Rust events → React overlay → Rust key decision → ReplacePort`

`Workflow`: `Idle → Capturing → Requesting → Presenting → Replacing|Cancelling → Idle`. Capture snapshots the clipboard, then a native platform port dispatches Copy under an operation token and returns a receipt binding an observed write to that operation and source application using platform evidence. Marker polling (~50 ms, at most 10 attempts) proves ordering only. Unattributed or competing text is preserved as `capture_ambiguity` and never reaches proxy/replacement. Poll expiry remains `Capturing` until cancellation plus quiescence is proved or an attributed late completion is drained under marker guards; unavailable proof preserves current state and fails viability.

Replacement still snapshots before writing, records Nitido's post-write marker, pastes, and waits its required bounded interval. Cleanup restores only when the current marker exactly matches the recorded post-write marker and all guards pass. Later writes, including identical content, are preserved; missing or ambiguous marker authority preserves current state and fails viability. Fingerprints validate payload integrity only. Real-app receipts prove platform attribution and lifecycle behavior; no universal OS API is assumed. macOS tests a pre-created non-focusable/always-on-top window because `setFocusable(false)` cannot immediately unfocus it.

Each operation has `requestId`/`generation`. New shortcut/Escape aborts every requested stream. Stale events are ignored. Chunks become selectable only after `completed`; requested streams fail independently.

## File Changes

| Path | Action | Responsibility |
|---|---|---|
| `tools/native-spike/{src,evidence}/` | Create | Disposable adapters/receipt |
| `apps/desktop/src-tauri/src/{workflow,ports,platform}/` | Create | State machines and OS adapters |
| `apps/desktop/src-tauri/capabilities/{macos,windows}.json` | Create | Platform-scoped ACL |
| `apps/desktop/src/{overlay,settings,history,contracts}/`, `apps/desktop/src/styles/theme.css` | Create | Galley UI, reducer, binding tokens |
| `contracts/`, `services/proxy/{domain,ports,adapters}/` | Create | Contracts and server authority |
| `tests/{contract,platform}/`, `evidence/{phase-1,release}/` | Create | Tests/receipts |
| `.github/workflows/{ci,release}.yml` | Create | Dual-OS gates |

## Interfaces / Contracts

Rust emits typed workflow/stream/usage events with request, generation, output kind. React sends intents; Rust validates state/entitlement.

`POST /v1/transformations` streams entitlement-derived outputs: Free requests only corrected; eligible requests stream corrected and improved in parallel. Idempotent `POST /v1/transformations/{requestId}/cancel` cancels every requested stream. Validation, identity, subscription, quota precede cache/provider access. Free: exactly 10 corrected corrections/day, no expiry. Pro: unlimited, improved mode, tone, local history, 7.99 EUR/month or 69 EUR/year. Cache keys are secret HMACs of source, locale, mode/tone, prompt version, route; TTL needs privacy approval. Hits enforce quota. No server history/client provider keys.

Separate stores hold preferences, OS-protected sessions, and opt-in Pro history; source/output persists nowhere else.

## Galley/Galerada UI Constraints

- **Colors:** ink `#1A1A1F`; paper `#FCFCFA`; graphite `#6E6E78`; rule `#E4E4E0`; fix `#1F6F6B`; lift `#6D5BD0`.
- **Fonts:** Newsreader for user text; Instrument Sans for UI; Geist Mono for shortcuts/proof marks.
- **Signature:** discrete left-margin proof marks on changed lines; changed-word hover reveals its reason; no red underlines/warning bubbles.
- **Motion:** enter from `translateY(8px)` plus opacity over 180ms; stream word-by-word; chosen mode gives a subtle accent flash fading over 120ms; reduce under `prefers-reduced-motion`.
- **Overlay:** fixed 560px width; content height capped at 70% of screen; cursor-adjacent with edge correction and safe overflow.
- **Keys:** Enter always accepts corrected; Shift+Enter accepts improved when available and entitled; Cmd/Ctrl+C copies without replacement; Escape cancels/closes; Tab changes only visual focus/preview and never changes Enter's action. Rust owns these keys.
- **Spanish states:** loading skeletons/streaming lines; no selection `Selecciona un texto y vuelve a pulsar ⌥⌘C`; offline `Sin conexión. Nítido necesita internet para corregir.`; limit `Has usado tus 10 correcciones de hoy` plus upgrade path; too-long warning with process-in-parts option; missing-macOS-permission guide.

## Testing Strategy

| Layer | Evidence |
|---|---|
| Rust unit/integration | Source/operation attribution; competing/ambiguous writes; post-final-poll completion; cancellation/quiescence success and unavailable-proof failure; existing exact-marker restoration guards; mocked ports and spies |
| TypeScript component/unit | Event reducer, all states, overflow, visible focus, reduced motion, stale events; accessible-role queries |
| API contract | Auth/entitlement/quota before cache/provider, Free corrected-only with no improved provider/event, Pro parallel/partial failure, cancellation, validation, redaction/no keys |
| Platform/release | Human harness: five apps/OS, focus/clipboard hashes, keys, videos/logs; CI checks receipts. Signing/notarization remain OS-runner gates |

## Threat Matrix

| Boundary | Applicability | Design response / RED test |
|---|---|---|
| Documentation-like paths | N/A: no executable classification | None |
| Git repository selection | N/A: no Git automation | None |
| Commit state | N/A: no commit automation | None |
| Push state | N/A: no push automation | None |
| PR commands | N/A: no PR automation | None |
| Native input/clipboard integration | Applicable | Platform receipt attributes source app/Copy operation; token lifecycle proves quiescence or drains late completion; exact marker authorizes restore only. RED includes competing/ambiguous writes, post-final-poll completion, unavailable quiescence, existing marker faults, and focus theft |

## Migration / Rollout

No migration. Failed spike stops promotion. Rollback disables shortcut/overlay and restores the prior artifact.

## Open Questions

- [ ] **Before production:** approve identity/reset, input maximum, cache/privacy retention, history lifecycle/protection, tones, and Windows signing. Vendor choices remain adapters and do not block spike/fakes.
