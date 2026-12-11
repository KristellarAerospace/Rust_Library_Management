pub mod appointment_service;
pub mod doctor_service;
pub mod patient_service;
pub mod report_service;

pub use appointment_service::AppointmentService;
pub use doctor_service::DoctorService;
pub use patient_service::PatientService;
pub use report_service::{DoctorAppointmentStats, ReportService};
