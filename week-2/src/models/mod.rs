//! Data models. I re-export every type here so callers write
//! `models::Patient` and not `models::patient::Patient`.

pub mod appointment;
pub mod doctor;
pub mod patient;

pub use appointment::{Appointment, AppointmentStatus};
pub use doctor::Doctor;
pub use patient::{Gender, Patient, PatientStatus};
