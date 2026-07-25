use crate::windows_viability::{
    classify_windows_observation, AttributionAuthority, WindowIdentity, WindowsViabilityOutcome,
};

#[test]
fn windows_observation_is_always_inconclusive_without_operation_attribution() {
    let outcome = classify_windows_observation(
        WindowIdentity {
            handle: 12,
            process_id: 42,
        },
        7,
    );

    assert_eq!(
        outcome,
        WindowsViabilityOutcome::Inconclusive {
            foreground: WindowIdentity {
                handle: 12,
                process_id: 42,
            },
            clipboard_sequence: 7,
            attribution: AttributionAuthority::Unavailable,
        }
    );
}

#[test]
fn windows_probe_never_constructs_an_accepted_capture_receipt() {
    let outcome = classify_windows_observation(
        WindowIdentity {
            handle: 12,
            process_id: 42,
        },
        7,
    );

    assert!(matches!(
        outcome,
        WindowsViabilityOutcome::Inconclusive { .. }
    ));
}
