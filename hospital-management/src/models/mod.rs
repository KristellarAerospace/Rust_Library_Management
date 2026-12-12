pub mod appointment;
pub mod doctor;
pub mod patient;

pub use appointment::{Appointment, AppointmentStatus, BillableAppointment};
pub use doctor::Doctor;
pub use patient::{Gender, Patient, PatientStatus};
