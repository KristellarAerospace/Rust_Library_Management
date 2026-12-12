pub mod errors;
pub mod models;
pub mod services;
pub mod storage;
pub mod traits;

pub use errors::HospitalError;
pub use models::{
    Appointment, AppointmentStatus, BillableAppointment, Doctor, Gender, Patient, PatientStatus,
};
pub use services::{AppointmentService, DoctorAppointmentStats, DoctorService, PatientService};
pub use storage::HospitalStorage;
pub use traits::{find_by_id, find_by_id_mut, Calculable, DisplayInfo, Validatable};
