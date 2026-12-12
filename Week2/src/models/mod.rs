
pub mod patient;
pub mod doctor;
pub mod appointment;


// Re-export commonly used structs and enums
pub use patient::{Gender, Patient, PatientStatus};
pub use doctor::Doctor;
pub use appointment::{Appointment, AppointmentStatus};
