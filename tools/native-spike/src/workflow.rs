//! Capture decisions remain fail-closed until platform adapters provide attribution.

use crate::ports::{CapturePort, PortError};
use crate::receipt::{CaptureReceipt, OperationToken, PlatformEvidence, SourceApplication};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CaptureDecision {
    Accepted { text: String },
    Rejected,
}

pub fn capture_once(
    port: &mut impl CapturePort,
    expected_source: SourceApplication,
    operation: OperationToken,
) -> Result<CaptureDecision, PortError> {
    port.dispatch_copy(expected_source.clone(), operation)?;

    let Some(receipt) = port.observe_capture()? else {
        return Ok(CaptureDecision::Rejected);
    };

    if receipt_is_attributed(&receipt, &expected_source, operation) {
        Ok(CaptureDecision::Accepted { text: receipt.text })
    } else {
        Ok(CaptureDecision::Rejected)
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
