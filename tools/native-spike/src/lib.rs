//! Disposable deterministic contracts for the Phase-1 native workflow spike.

pub mod direct;
pub mod ports;
pub mod receipt;
pub mod windows_viability;
pub mod workflow;

#[cfg(test)]
mod workflow_test;

#[cfg(test)]
mod windows_viability_test;
