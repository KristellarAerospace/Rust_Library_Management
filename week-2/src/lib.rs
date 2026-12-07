//! Week 2, Assignment E: Hospital Appointment & Patient Management System.
//!
//! I split the crate into a library and a thin binary. Everything that holds a
//! business rule lives here so the integration tests in `tests/` can drive it
//! directly; `main.rs` only reads input, calls into this crate and prints.
//!
//! - `models`   – the plain data: `Patient`, `Doctor`, `Appointment` and their enums.
//! - `services` – every operation, written as `impl Storage` blocks, one file per entity.
//! - `storage`  – the in-memory `Storage` that owns all records, plus the generic ID search.
//! - `traits`   – `DisplayInfo`, `Validatable`, `Calculable`.
//! - `errors`   – `HospitalError`, the one error type every service returns.

pub mod errors;
pub mod models;
pub mod services;
pub mod storage;
pub mod traits;
