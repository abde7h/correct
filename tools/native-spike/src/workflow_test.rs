use crate::ports::{
    FocusReceipt, MockCapturePort, MockFocusAuthority, MockReplacementPort, Quiescence,
};
use crate::receipt::{
    CaptureReceipt, ClipboardSnapshot, OperationToken, PlatformEvidence, SourceApplication,
    WriteMarker,
};
use crate::workflow::{
    capture_once, capture_with_poll_limit, dispatch_replacement_after_non_activating_action,
    restore_original_if_owned, snapshot_before_capture, viability_failure_for_cleanup,
    viability_failure_for_snapshot, CaptureDecision, CleanupDecision,
    NonActivatingOverlayKeyAction, ReplacementDecision, ViabilityFailure, ViabilityFailureRecord,
};

fn source() -> SourceApplication {
    SourceApplication {
        application_id: "com.example.editor".into(),
        process_id: 42,
    }
}

fn receipt(
    operation: OperationToken,
    receipt_source: SourceApplication,
    operation_token_matches: bool,
    source_application_matches: bool,
) -> CaptureReceipt {
    CaptureReceipt {
        operation,
        source: receipt_source,
        observed_marker: WriteMarker(11),
        text: "selected text".into(),
        evidence: PlatformEvidence::Mock {
            operation_token_matches,
            source_application_matches,
        },
    }
}

fn port(observation: CaptureReceipt) -> MockCapturePort {
    MockCapturePort::new(
        ClipboardSnapshot {
            text: "before".into(),
            marker: 3,
        },
        [observation],
    )
}

#[test]
fn accepts_only_a_receipt_attributed_to_the_dispatched_source_and_operation() {
    let expected_source = source();
    let mut capture_port = port(receipt(
        OperationToken(7),
        expected_source.clone(),
        true,
        true,
    ));

    let decision = capture_once(
        &mut capture_port,
        expected_source.clone(),
        OperationToken(7),
    )
    .unwrap();

    assert_eq!(
        decision,
        CaptureDecision::Accepted {
            text: "selected text".into()
        }
    );
    assert_eq!(capture_port.dispatched[0].source, expected_source);
}

#[test]
fn rejects_unattributed_source_mismatched_and_operation_mismatched_receipts() {
    let expected_source = source();
    let cases = [
        receipt(OperationToken(7), expected_source.clone(), false, false),
        receipt(
            OperationToken(7),
            SourceApplication {
                application_id: "com.example.other".into(),
                process_id: 99,
            },
            true,
            true,
        ),
        receipt(OperationToken(8), expected_source.clone(), true, true),
    ];

    for observation in cases {
        let mut capture_port = port(observation);

        let decision = capture_once(
            &mut capture_port,
            expected_source.clone(),
            OperationToken(7),
        )
        .unwrap();

        assert_eq!(decision, CaptureDecision::Rejected);
    }
}

#[test]
fn rejects_unverified_macos_and_windows_receipts_until_a_platform_adapter_validates_them() {
    let expected_source = source();
    let mut macos = receipt(OperationToken(7), expected_source.clone(), true, true);
    macos.evidence = PlatformEvidence::Macos {
        audit_token: "unverified-audit-token".into(),
    };

    let mut windows = receipt(OperationToken(7), expected_source.clone(), true, true);
    windows.evidence = PlatformEvidence::Windows { process_handle: 42 };

    for observation in [macos, windows] {
        let mut capture_port = port(observation);

        let decision = capture_once(
            &mut capture_port,
            expected_source.clone(),
            OperationToken(7),
        )
        .unwrap();

        assert_eq!(decision, CaptureDecision::Rejected);
        assert_eq!(capture_port.pending_observations(), 0);
    }
}

#[test]
fn rejects_a_competing_first_write_without_reading_a_later_valid_receipt() {
    let expected_source = source();
    let foreign_first = receipt(
        OperationToken(8),
        SourceApplication {
            application_id: "com.example.foreign".into(),
            process_id: 99,
        },
        false,
        false,
    );
    let valid_later = receipt(OperationToken(7), expected_source.clone(), true, true);
    let mut capture_port = MockCapturePort::new(
        ClipboardSnapshot {
            text: "before".into(),
            marker: 3,
        },
        [foreign_first, valid_later],
    );

    let decision = capture_once(&mut capture_port, expected_source, OperationToken(7)).unwrap();

    assert_eq!(decision, CaptureDecision::Rejected);
    assert_eq!(capture_port.pending_observations(), 1);
}

#[test]
fn final_poll_expiry_quiesces_without_promoting_a_late_receipt() {
    let expected_source = source();
    let late_valid = receipt(OperationToken(7), expected_source.clone(), true, true);
    let mut capture_port = MockCapturePort::with_polls(
        ClipboardSnapshot {
            text: "before".into(),
            marker: 3,
        },
        [None, None, Some(late_valid)],
        Quiescence::Confirmed,
    );

    let decision =
        capture_with_poll_limit(&mut capture_port, expected_source, OperationToken(7), 2).unwrap();

    assert_eq!(decision, CaptureDecision::TimedOutQuiescent);
    assert_eq!(capture_port.cancellation_requests(), 1);
    assert_eq!(capture_port.pending_observations(), 1);
}

#[test]
fn unavailable_quiescence_proof_fails_closed_without_text() {
    let mut capture_port = MockCapturePort::with_polls(
        ClipboardSnapshot {
            text: "before".into(),
            marker: 3,
        },
        [None],
        Quiescence::Unavailable,
    );

    let decision =
        capture_with_poll_limit(&mut capture_port, source(), OperationToken(7), 1).unwrap();

    assert_eq!(decision, CaptureDecision::QuiescenceUnavailable);
    assert_eq!(capture_port.cancellation_requests(), 1);
}

#[test]
fn drains_an_attributed_late_completion_without_promoting_its_text() {
    let expected_source = source();
    let late_valid = receipt(OperationToken(7), expected_source.clone(), true, true);
    let mut capture_port = MockCapturePort::with_polls(
        ClipboardSnapshot {
            text: "before".into(),
            marker: 3,
        },
        [None, Some(late_valid)],
        Quiescence::Unavailable,
    );
    capture_port.set_clipboard("selected text", WriteMarker(11));

    let decision =
        capture_with_poll_limit(&mut capture_port, expected_source, OperationToken(7), 1).unwrap();

    assert_eq!(decision, CaptureDecision::LateCompletionDrained);
    assert_ne!(
        decision,
        CaptureDecision::Accepted {
            text: "selected text".into()
        }
    );
    assert_eq!(capture_port.pending_observations(), 0);
}

#[test]
fn late_drain_rejects_an_ambiguous_or_foreign_first_receipt_without_reading_a_later_valid_receipt()
{
    let expected_source = source();
    let ambiguous_first = receipt(OperationToken(7), expected_source.clone(), false, true);
    let foreign_first = receipt(
        OperationToken(8),
        SourceApplication {
            application_id: "com.example.foreign".into(),
            process_id: 99,
        },
        false,
        false,
    );
    let valid_later = receipt(OperationToken(7), expected_source.clone(), true, true);

    for first_receipt in [ambiguous_first, foreign_first] {
        let mut capture_port = MockCapturePort::with_polls(
            ClipboardSnapshot {
                text: "before".into(),
                marker: 3,
            },
            [None, Some(first_receipt), Some(valid_later.clone())],
            Quiescence::Unavailable,
        );
        capture_port.set_clipboard("ambiguous text", WriteMarker(11));

        let decision = capture_with_poll_limit(
            &mut capture_port,
            expected_source.clone(),
            OperationToken(7),
            1,
        )
        .unwrap();

        assert_eq!(decision, CaptureDecision::LateDrainRejected);
        assert_eq!(capture_port.pending_observations(), 1);
    }
}

#[test]
fn accepts_a_valid_receipt_before_the_allowed_poll_window_expires() {
    let expected_source = source();
    let mut capture_port = MockCapturePort::with_polls(
        ClipboardSnapshot {
            text: "before".into(),
            marker: 3,
        },
        [
            None,
            Some(receipt(
                OperationToken(7),
                expected_source.clone(),
                true,
                true,
            )),
        ],
        Quiescence::Unavailable,
    );

    let decision =
        capture_with_poll_limit(&mut capture_port, expected_source, OperationToken(7), 2).unwrap();

    assert_eq!(
        decision,
        CaptureDecision::Accepted {
            text: "selected text".into()
        }
    );
    assert_eq!(capture_port.cancellation_requests(), 0);
}

#[test]
fn dispatches_mocked_replacement_only_when_source_focus_is_retained_before_and_after_action() {
    let expected_source = source();
    let mut focus = MockFocusAuthority::new(
        FocusReceipt::SourceRetained(expected_source.clone()),
        FocusReceipt::SourceRetained(expected_source.clone()),
    );
    let mut replacement = MockReplacementPort::default();

    let decision = dispatch_replacement_after_non_activating_action(
        &mut focus,
        &mut replacement,
        expected_source.clone(),
        NonActivatingOverlayKeyAction::AcceptCorrected,
    )
    .unwrap();

    assert_eq!(decision, ReplacementDecision::Dispatched);
    assert_eq!(replacement.requests(), &[expected_source]);
}

#[test]
fn focus_theft_or_changed_source_before_or_after_the_action_fails_closed_without_replacement() {
    let expected_source = source();
    let other_source = SourceApplication {
        application_id: "com.example.other".into(),
        process_id: 99,
    };

    for (before, after) in [
        (
            FocusReceipt::SourceRetained(other_source.clone()),
            FocusReceipt::SourceRetained(expected_source.clone()),
        ),
        (
            FocusReceipt::SourceRetained(expected_source.clone()),
            FocusReceipt::SourceRetained(other_source.clone()),
        ),
    ] {
        let mut focus = MockFocusAuthority::new(before, after);
        let mut replacement = MockReplacementPort::default();

        let decision = dispatch_replacement_after_non_activating_action(
            &mut focus,
            &mut replacement,
            expected_source.clone(),
            NonActivatingOverlayKeyAction::AcceptCorrected,
        )
        .unwrap();

        assert_eq!(decision, ReplacementDecision::FocusNotRetained);
        assert!(replacement.requests().is_empty());
    }
}

#[test]
fn unavailable_focus_proof_fails_closed_without_promoting_a_replacement_request() {
    let expected_source = source();
    let mut focus = MockFocusAuthority::new(
        FocusReceipt::SourceRetained(expected_source.clone()),
        FocusReceipt::Unavailable,
    );
    let mut replacement = MockReplacementPort::default();

    let decision = dispatch_replacement_after_non_activating_action(
        &mut focus,
        &mut replacement,
        expected_source,
        NonActivatingOverlayKeyAction::AcceptCorrected,
    )
    .unwrap();

    assert_eq!(decision, ReplacementDecision::FocusNotRetained);
    assert!(replacement.requests().is_empty());
}

#[test]
fn snapshots_the_original_clipboard_and_authoritative_marker_before_capture() {
    let original = ClipboardSnapshot {
        text: "original clipboard".into(),
        marker: 3,
    };
    let mut capture_port = MockCapturePort::new(original.clone(), []);

    let snapshot = snapshot_before_capture(&mut capture_port).unwrap();

    assert_eq!(snapshot, original);
}

#[test]
fn restores_the_original_snapshot_only_while_its_marker_is_current() {
    let original = ClipboardSnapshot {
        text: "original clipboard".into(),
        marker: 3,
    };
    let mut capture_port = MockCapturePort::new(original.clone(), []);
    capture_port.set_clipboard("nitido temporary", WriteMarker(11));

    let decision = restore_original_if_owned(&mut capture_port, original, WriteMarker(11));

    assert_eq!(decision, CleanupDecision::Restored);
    assert_eq!(capture_port.clipboard_text(), "original clipboard");
}

#[test]
fn preserves_a_later_different_marker_with_different_content() {
    let original = ClipboardSnapshot {
        text: "original clipboard".into(),
        marker: 3,
    };
    let mut capture_port = MockCapturePort::new(original.clone(), []);
    capture_port.set_clipboard("another application", WriteMarker(12));

    let decision = restore_original_if_owned(&mut capture_port, original, WriteMarker(11));

    assert_eq!(decision, CleanupDecision::PreservedDifferentMarker);
    assert_eq!(capture_port.clipboard_text(), "another application");
}

#[test]
fn preserves_an_identical_content_race_when_its_marker_is_different() {
    let original = ClipboardSnapshot {
        text: "original clipboard".into(),
        marker: 3,
    };
    let mut capture_port = MockCapturePort::new(original.clone(), []);
    capture_port.set_clipboard("original clipboard", WriteMarker(12));

    let decision = restore_original_if_owned(&mut capture_port, original, WriteMarker(11));

    assert_eq!(decision, CleanupDecision::PreservedDifferentMarker);
    assert_eq!(capture_port.clipboard_text(), "original clipboard");
}

#[test]
fn unavailable_marker_proof_preserves_the_current_clipboard() {
    let original = ClipboardSnapshot {
        text: "original clipboard".into(),
        marker: 3,
    };
    let mut capture_port = MockCapturePort::new(original.clone(), []);
    capture_port.set_clipboard("later clipboard", WriteMarker(12));
    capture_port.fail_marker_reads();

    let decision = restore_original_if_owned(&mut capture_port, original, WriteMarker(11));

    assert_eq!(decision, CleanupDecision::PreservedNoMarkerProof);
    assert_eq!(capture_port.clipboard_text(), "later clipboard");
}

#[test]
fn preserves_a_competing_write_that_arrives_at_the_conditional_restore_boundary() {
    let original = ClipboardSnapshot {
        text: "original clipboard".into(),
        marker: 3,
    };
    let mut capture_port = MockCapturePort::new(original.clone(), []);
    capture_port.set_clipboard("nitido temporary", WriteMarker(11));
    capture_port.set_competing_write_at_restore("newer clipboard", WriteMarker(12));

    let decision = restore_original_if_owned(&mut capture_port, original, WriteMarker(11));

    assert_eq!(decision, CleanupDecision::PreservedDifferentMarker);
    assert_eq!(capture_port.clipboard_text(), "newer clipboard");
}

#[test]
fn restore_write_fault_preserves_the_current_clipboard_and_records_a_redacted_failure() {
    let original = ClipboardSnapshot {
        text: "original clipboard".into(),
        marker: 3,
    };
    let mut capture_port = MockCapturePort::new(original.clone(), []);
    capture_port.set_clipboard("nitido temporary", WriteMarker(11));
    capture_port.fail_restore_write();

    let decision = restore_original_if_owned(&mut capture_port, original, WriteMarker(11));

    assert_eq!(decision, CleanupDecision::PreservedOperationalFault);
    assert_eq!(capture_port.clipboard_text(), "nitido temporary");
    assert_eq!(
        viability_failure_for_cleanup(&decision),
        Some(ViabilityFailureRecord {
            failure: ViabilityFailure::RestoreWriteFault
        })
    );
}

#[test]
fn snapshot_and_marker_proof_faults_record_distinct_redacted_viability_failures() {
    let original = ClipboardSnapshot {
        text: "selected text must not enter the receipt".into(),
        marker: 3,
    };
    let mut snapshot_fault_port = MockCapturePort::new(original.clone(), []);
    snapshot_fault_port.fail_snapshot();
    let snapshot_fault = snapshot_before_capture(&mut snapshot_fault_port).unwrap_err();

    let mut marker_fault_port = MockCapturePort::new(original, []);
    marker_fault_port.fail_marker_reads();
    let marker_fault = snapshot_before_capture(&mut marker_fault_port).unwrap_err();

    assert_eq!(
        viability_failure_for_snapshot(&snapshot_fault),
        Some(ViabilityFailureRecord {
            failure: ViabilityFailure::SnapshotProofUnavailable
        })
    );
    assert_eq!(
        viability_failure_for_snapshot(&marker_fault),
        Some(ViabilityFailureRecord {
            failure: ViabilityFailure::MarkerProofUnavailable
        })
    );
    let receipt = format!("{:?}", viability_failure_for_snapshot(&snapshot_fault));
    assert!(!receipt.contains("selected text"));
    assert!(!receipt.contains("generated output"));
    assert!(!receipt.contains("credential"));
}

#[test]
fn unavailable_restore_proof_is_distinct_from_later_marker_and_operational_fault() {
    let original = ClipboardSnapshot {
        text: "original clipboard".into(),
        marker: 3,
    };
    let mut capture_port = MockCapturePort::new(original.clone(), []);
    capture_port.set_clipboard("current clipboard", WriteMarker(11));
    capture_port.fail_marker_reads();

    let decision = restore_original_if_owned(&mut capture_port, original, WriteMarker(11));

    assert_eq!(decision, CleanupDecision::PreservedNoMarkerProof);
    assert_eq!(
        viability_failure_for_cleanup(&decision),
        Some(ViabilityFailureRecord {
            failure: ViabilityFailure::RestoreProofUnavailable
        })
    );
}
