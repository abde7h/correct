use crate::ports::MockCapturePort;
use crate::receipt::{
    CaptureReceipt, ClipboardSnapshot, OperationToken, PlatformEvidence, SourceApplication,
    WriteMarker,
};
use crate::workflow::{capture_once, CaptureDecision};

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
