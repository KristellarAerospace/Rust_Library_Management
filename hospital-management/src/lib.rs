pub mod errors;
pub mod models;
pub mod services;
pub mod storage;
pub mod traits;

pub use errors::HospitalError;
pub use models::{Appointment, AppointmentStatus, Doctor, Gender, Patient, PatientStatus};
pub use storage::{find_by_id, Hospital};
