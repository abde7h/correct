//! Deterministic pure-gate tests; OS acquisition is covered by the owned harness.
use super::{payload, post_valid, Receipt, Unavailable, WriteCapability};
use std::cell::Cell;

#[test]
fn pre_read_gate_exclusions_never_invoke_reader() {
    let reads = Cell::new(0);
    let reader = || {
        reads.set(reads.get() + 1);
        Ok(())
    };
    for state in [
        Unavailable::Access,
        Unavailable::Protected,
        Unavailable::Elevated,
        Unavailable::Secure,
        Unavailable::ProviderError,
        Unavailable::Unsupported,
        Unavailable::ReadOnly,
    ] {
        assert_eq!(payload(Err(state), &reader), Err(state));
    }
    assert_eq!(reads.get(), 0);
    assert_eq!(payload(Ok(()), reader), Ok(()));
    assert_eq!(reads.get(), 1);
}

#[test]
fn post_validation_rejects_every_change_including_text_only() {
    let stable = [true; 6]; // source, focus, provider, target, range, text
    assert!(post_valid(stable));
    for index in 0..stable.len() {
        let mut changed = stable;
        changed[index] = false;
        assert!(!post_valid(changed));
    }
}

#[test]
fn receipt_is_payload_free_and_non_writable() {
    let receipt = Receipt {
        write: WriteCapability::UnavailableNonAtomic,
    };
    let debug = format!("{receipt:?}");
    assert_eq!(debug, "Receipt { write: UnavailableNonAtomic }");
}
