pub mod appointment;
pub mod doctor;
pub mod patient;

pub use appointment::{Appointment, AppointmentFeeView, AppointmentStatus};
pub use doctor::Doctor;
pub use patient::{Gender, Patient, PatientStatus};
