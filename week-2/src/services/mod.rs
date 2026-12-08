//! All operations, as `impl Storage` blocks split one file per entity. Rust
//! lets one type have `impl` blocks in several modules, so callers get a single
//! `Storage` handle while each file stays about one thing.

pub mod appointment_service;
pub mod doctor_service;
pub mod patient_service;
