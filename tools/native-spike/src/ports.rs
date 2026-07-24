use std::collections::VecDeque;

use crate::receipt::{CaptureReceipt, ClipboardSnapshot, OperationToken, SourceApplication};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PortError {
    Unavailable,
}

pub trait CapturePort {
    fn snapshot_clipboard(&self) -> Result<ClipboardSnapshot, PortError>;
    fn dispatch_copy(
        &mut self,
        source: SourceApplication,
        operation: OperationToken,
    ) -> Result<(), PortError>;
    fn observe_capture(&mut self) -> Result<Option<CaptureReceipt>, PortError>;
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CopyDispatch {
    pub source: SourceApplication,
    pub operation: OperationToken,
}

#[derive(Debug)]
pub struct MockCapturePort {
    snapshot: ClipboardSnapshot,
    observations: VecDeque<CaptureReceipt>,
    pub dispatched: Vec<CopyDispatch>,
}

impl MockCapturePort {
    pub fn new(
        snapshot: ClipboardSnapshot,
        observations: impl IntoIterator<Item = CaptureReceipt>,
    ) -> Self {
        Self {
            snapshot,
            observations: observations.into_iter().collect(),
            dispatched: Vec::new(),
        }
    }

    pub fn pending_observations(&self) -> usize {
        self.observations.len()
    }
}

impl CapturePort for MockCapturePort {
    fn snapshot_clipboard(&self) -> Result<ClipboardSnapshot, PortError> {
        Ok(self.snapshot.clone())
    }

    fn dispatch_copy(
        &mut self,
        source: SourceApplication,
        operation: OperationToken,
    ) -> Result<(), PortError> {
        self.dispatched.push(CopyDispatch { source, operation });
        Ok(())
    }

    fn observe_capture(&mut self) -> Result<Option<CaptureReceipt>, PortError> {
        Ok(self.observations.pop_front())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::receipt::{PlatformEvidence, WriteMarker};

    fn source() -> SourceApplication {
        SourceApplication {
            application_id: "com.example.editor".into(),
            process_id: 42,
        }
    }

    fn receipt() -> CaptureReceipt {
        CaptureReceipt {
            operation: OperationToken(7),
            source: source(),
            observed_marker: WriteMarker(11),
            text: "selected text".into(),
            evidence: PlatformEvidence::Mock {
                operation_token_matches: true,
                source_application_matches: true,
            },
        }
    }

    #[test]
    fn mock_port_records_the_copy_dispatch() {
        let snapshot = ClipboardSnapshot {
            text: "before".into(),
            marker: 3,
        };
        let mut port = MockCapturePort::new(snapshot, []);

        port.dispatch_copy(source(), OperationToken(7)).unwrap();

        assert_eq!(port.dispatched.len(), 1);
        assert_eq!(port.dispatched[0].operation, OperationToken(7));
        assert_eq!(port.dispatched[0].source, source());
    }

    #[test]
    fn mock_port_returns_receipts_in_observed_order() {
        let snapshot = ClipboardSnapshot {
            text: "before".into(),
            marker: 3,
        };
        let expected = receipt();
        let mut port = MockCapturePort::new(snapshot, [expected.clone()]);

        assert_eq!(port.observe_capture().unwrap(), Some(expected));
        assert_eq!(port.observe_capture().unwrap(), None);
    }
}
