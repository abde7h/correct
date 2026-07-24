//! Capture decisions remain fail-closed until platform adapters provide attribution.

use crate::ports::{
    CapturePort, ConditionalRestore, FocusAuthority, FocusReceipt, PortError, Quiescence,
    ReplacementPort,
};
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
    LateCompletionDrained,
    LateDrainRejected,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NonActivatingOverlayKeyAction {
    AcceptCorrected,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReplacementDecision {
    Dispatched,
    FocusNotRetained,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CleanupDecision {
    Restored,
    PreservedDifferentMarker,
    PreservedNoMarkerProof,
    PreservedOperationalFault,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ViabilityFailure {
    SnapshotProofUnavailable,
    MarkerProofUnavailable,
    RestoreProofUnavailable,
    RestoreWriteFault,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ViabilityFailureRecord {
    pub failure: ViabilityFailure,
}

pub fn snapshot_before_capture(
    port: &mut impl CapturePort,
) -> Result<ClipboardSnapshot, PortError> {
    let snapshot = port.snapshot_clipboard()?;
    let marker = port.current_marker()?;

    if marker == WriteMarker(snapshot.marker) {
        Ok(snapshot)
    } else {
        Err(PortError::MarkerProofUnavailable)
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
        ConditionalRestore::WriteFault => CleanupDecision::PreservedOperationalFault,
    }
}

pub fn viability_failure_for_snapshot(error: &PortError) -> Option<ViabilityFailureRecord> {
    match error {
        PortError::SnapshotProofUnavailable => Some(ViabilityFailureRecord {
            failure: ViabilityFailure::SnapshotProofUnavailable,
        }),
        PortError::MarkerProofUnavailable => Some(ViabilityFailureRecord {
            failure: ViabilityFailure::MarkerProofUnavailable,
        }),
        PortError::Unavailable => None,
    }
}

pub fn viability_failure_for_cleanup(decision: &CleanupDecision) -> Option<ViabilityFailureRecord> {
    match decision {
        CleanupDecision::PreservedNoMarkerProof => Some(ViabilityFailureRecord {
            failure: ViabilityFailure::RestoreProofUnavailable,
        }),
        CleanupDecision::PreservedOperationalFault => Some(ViabilityFailureRecord {
            failure: ViabilityFailure::RestoreWriteFault,
        }),
        CleanupDecision::Restored | CleanupDecision::PreservedDifferentMarker => None,
    }
}

pub fn capture_once(
    port: &mut impl CapturePort,
    expected_source: SourceApplication,
    operation: OperationToken,
) -> Result<CaptureDecision, PortError> {
    capture_with_poll_limit(port, expected_source, operation, 1)
}

pub fn dispatch_replacement_after_non_activating_action(
    focus: &mut impl FocusAuthority,
    replacement: &mut impl ReplacementPort,
    source: SourceApplication,
    _action: NonActivatingOverlayKeyAction,
) -> Result<ReplacementDecision, PortError> {
    if !source_focus_matches(
        focus.prove_source_focus_before_overlay_key_action(&source),
        &source,
    ) {
        return Ok(ReplacementDecision::FocusNotRetained);
    }

    if !source_focus_matches(
        focus.verify_source_focus_before_replacement(&source),
        &source,
    ) {
        return Ok(ReplacementDecision::FocusNotRetained);
    }

    replacement.dispatch_replacement(source)?;
    Ok(ReplacementDecision::Dispatched)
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
        Quiescence::Unavailable => drain_late_completion(port, &expected_source, operation),
    }
}

fn drain_late_completion(
    port: &mut impl CapturePort,
    expected_source: &SourceApplication,
    operation: OperationToken,
) -> Result<CaptureDecision, PortError> {
    let Some(receipt) = port.observe_capture()? else {
        return Ok(CaptureDecision::QuiescenceUnavailable);
    };

    if !receipt_is_attributed(&receipt, expected_source, operation) {
        return Ok(CaptureDecision::LateDrainRejected);
    }

    match port.current_marker() {
        Ok(marker) if marker == receipt.observed_marker => {
            Ok(CaptureDecision::LateCompletionDrained)
        }
        Ok(_) => Ok(CaptureDecision::LateDrainRejected),
        Err(_) => Ok(CaptureDecision::QuiescenceUnavailable),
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

fn source_focus_matches(receipt: FocusReceipt, expected_source: &SourceApplication) -> bool {
    matches!(receipt, FocusReceipt::SourceRetained(source) if source == *expected_source)
}
