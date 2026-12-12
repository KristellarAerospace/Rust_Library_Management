pub mod patient;
pub mod doctor;
pub mod appointment;
pub use patient::{Gender, Patient, PatientStatus};
pub use doctor::Doctor;
pub use appointment::{Appointment, AppointmentStatus};
