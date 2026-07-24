use std::collections::VecDeque;

use crate::receipt::{
    CaptureReceipt, ClipboardSnapshot, OperationToken, SourceApplication, WriteMarker,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PortError {
    Unavailable,
    SnapshotProofUnavailable,
    MarkerProofUnavailable,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Quiescence {
    Confirmed,
    Unavailable,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConditionalRestore {
    Restored,
    MarkerChanged,
    Unavailable,
    WriteFault,
}

pub trait CapturePort {
    fn snapshot_clipboard(&self) -> Result<ClipboardSnapshot, PortError>;
    fn current_marker(&self) -> Result<WriteMarker, PortError>;
    fn restore_snapshot_if_marker(
        &mut self,
        expected_marker: WriteMarker,
        snapshot: ClipboardSnapshot,
    ) -> ConditionalRestore;
    fn dispatch_copy(
        &mut self,
        source: SourceApplication,
        operation: OperationToken,
    ) -> Result<(), PortError>;
    fn observe_capture(&mut self) -> Result<Option<CaptureReceipt>, PortError>;
    fn cancel_and_prove_quiescence(
        &mut self,
        operation: OperationToken,
    ) -> Result<Quiescence, PortError>;
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CopyDispatch {
    pub source: SourceApplication,
    pub operation: OperationToken,
}

#[derive(Debug)]
pub struct MockCapturePort {
    snapshot: ClipboardSnapshot,
    clipboard: ClipboardSnapshot,
    observations: VecDeque<Option<CaptureReceipt>>,
    quiescence: Quiescence,
    snapshot_available: bool,
    marker_reads_available: bool,
    restore_write_available: bool,
    competing_write_at_restore: Option<ClipboardSnapshot>,
    pub dispatched: Vec<CopyDispatch>,
    cancellation_requests: Vec<OperationToken>,
}

impl MockCapturePort {
    pub fn new(
        snapshot: ClipboardSnapshot,
        observations: impl IntoIterator<Item = CaptureReceipt>,
    ) -> Self {
        Self {
            clipboard: snapshot.clone(),
            snapshot,
            observations: observations.into_iter().map(Some).collect(),
            quiescence: Quiescence::Confirmed,
            snapshot_available: true,
            marker_reads_available: true,
            restore_write_available: true,
            competing_write_at_restore: None,
            dispatched: Vec::new(),
            cancellation_requests: Vec::new(),
        }
    }

    pub fn with_polls(
        snapshot: ClipboardSnapshot,
        observations: impl IntoIterator<Item = Option<CaptureReceipt>>,
        quiescence: Quiescence,
    ) -> Self {
        Self {
            clipboard: snapshot.clone(),
            snapshot,
            observations: observations.into_iter().collect(),
            quiescence,
            snapshot_available: true,
            marker_reads_available: true,
            restore_write_available: true,
            competing_write_at_restore: None,
            dispatched: Vec::new(),
            cancellation_requests: Vec::new(),
        }
    }

    pub fn pending_observations(&self) -> usize {
        self.observations.len()
    }

    pub fn cancellation_requests(&self) -> usize {
        self.cancellation_requests.len()
    }

    pub fn set_clipboard(&mut self, text: impl Into<String>, marker: WriteMarker) {
        self.clipboard = ClipboardSnapshot {
            text: text.into(),
            marker: marker.0,
        };
    }

    pub fn clipboard_text(&self) -> &str {
        &self.clipboard.text
    }

    pub fn fail_marker_reads(&mut self) {
        self.marker_reads_available = false;
    }

    pub fn fail_snapshot(&mut self) {
        self.snapshot_available = false;
    }

    pub fn fail_restore_write(&mut self) {
        self.restore_write_available = false;
    }

    pub fn set_competing_write_at_restore(&mut self, text: impl Into<String>, marker: WriteMarker) {
        self.competing_write_at_restore = Some(ClipboardSnapshot {
            text: text.into(),
            marker: marker.0,
        });
    }
}

impl CapturePort for MockCapturePort {
    fn snapshot_clipboard(&self) -> Result<ClipboardSnapshot, PortError> {
        self.snapshot_available
            .then_some(self.snapshot.clone())
            .ok_or(PortError::SnapshotProofUnavailable)
    }

    fn current_marker(&self) -> Result<WriteMarker, PortError> {
        self.marker_reads_available
            .then_some(WriteMarker(self.clipboard.marker))
            .ok_or(PortError::MarkerProofUnavailable)
    }

    fn restore_snapshot_if_marker(
        &mut self,
        expected_marker: WriteMarker,
        snapshot: ClipboardSnapshot,
    ) -> ConditionalRestore {
        if !self.marker_reads_available {
            return ConditionalRestore::Unavailable;
        }
        if !self.restore_write_available {
            return ConditionalRestore::WriteFault;
        }
        if let Some(competing_write) = self.competing_write_at_restore.take() {
            self.clipboard = competing_write;
        }
        if self.clipboard.marker != expected_marker.0 {
            return ConditionalRestore::MarkerChanged;
        }
        self.clipboard = snapshot;
        ConditionalRestore::Restored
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
        Ok(self.observations.pop_front().flatten())
    }

    fn cancel_and_prove_quiescence(
        &mut self,
        operation: OperationToken,
    ) -> Result<Quiescence, PortError> {
        self.cancellation_requests.push(operation);
        Ok(self.quiescence.clone())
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
