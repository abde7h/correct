//! Capture receipts carry attribution evidence; markers only establish ordering.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClipboardSnapshot {
    pub text: String,
    pub marker: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceApplication {
    pub application_id: String,
    pub process_id: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OperationToken(pub u64);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WriteMarker(pub u64);

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PlatformEvidence {
    Mock {
        operation_token_matches: bool,
        source_application_matches: bool,
    },
    Macos {
        audit_token: String,
    },
    Windows {
        process_handle: u64,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CaptureReceipt {
    pub operation: OperationToken,
    pub source: SourceApplication,
    pub observed_marker: WriteMarker,
    pub text: String,
    pub evidence: PlatformEvidence,
}
