//! Capture decisions remain fail-closed until platform adapters provide attribution.

use crate::ports::{CapturePort, ConditionalRestore, PortError, Quiescence};
use crate::receipt::{
    CaptureReceipt, ClipboardSnapshot, OperationToken, PlatformEvidence, SourceApplication,
    WriteMarker,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CaptureDecision {
    Accepted { text: String },
    Rejected,
    TimedOutQuiescent,
    QuiescenceUnavailable,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CleanupDecision {
    Restored,
    PreservedDifferentMarker,
    PreservedNoMarkerProof,
}

pub fn snapshot_before_capture(
    port: &mut impl CapturePort,
) -> Result<ClipboardSnapshot, PortError> {
    let snapshot = port.snapshot_clipboard()?;
    let marker = port.current_marker()?;

    if marker == WriteMarker(snapshot.marker) {
        Ok(snapshot)
    } else {
        Err(PortError::Unavailable)
    }
}

pub fn restore_original_if_owned(
    port: &mut impl CapturePort,
    original: ClipboardSnapshot,
    operation_marker: WriteMarker,
) -> CleanupDecision {
    match port.restore_snapshot_if_marker(operation_marker, original) {
        ConditionalRestore::Restored => CleanupDecision::Restored,
        ConditionalRestore::MarkerChanged => CleanupDecision::PreservedDifferentMarker,
        ConditionalRestore::Unavailable => CleanupDecision::PreservedNoMarkerProof,
    }
}

pub fn capture_once(
    port: &mut impl CapturePort,
    expected_source: SourceApplication,
    operation: OperationToken,
) -> Result<CaptureDecision, PortError> {
    capture_with_poll_limit(port, expected_source, operation, 1)
}

pub fn capture_with_poll_limit(
    port: &mut impl CapturePort,
    expected_source: SourceApplication,
    operation: OperationToken,
    poll_limit: usize,
) -> Result<CaptureDecision, PortError> {
    port.dispatch_copy(expected_source.clone(), operation)?;

    for _ in 0..poll_limit {
        let Some(receipt) = port.observe_capture()? else {
            continue;
        };

        return if receipt_is_attributed(&receipt, &expected_source, operation) {
            Ok(CaptureDecision::Accepted { text: receipt.text })
        } else {
            Ok(CaptureDecision::Rejected)
        };
    }

    match port.cancel_and_prove_quiescence(operation)? {
        Quiescence::Confirmed => Ok(CaptureDecision::TimedOutQuiescent),
        Quiescence::Unavailable => Ok(CaptureDecision::QuiescenceUnavailable),
    }
}

fn receipt_is_attributed(
    receipt: &CaptureReceipt,
    expected_source: &SourceApplication,
    expected_operation: OperationToken,
) -> bool {
    receipt.operation == expected_operation
        && receipt.source == *expected_source
        && matches!(
            receipt.evidence,
            PlatformEvidence::Mock {
                operation_token_matches: true,
                source_application_matches: true,
            }
        )
}
