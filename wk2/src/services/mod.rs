//! Business rules. Each service owns its records and lends them out by
//! reference, so they can only be changed through the service's methods.

pub mod appointment_service;
pub mod doctor_service;
pub mod patient_service;

pub use appointment_service::{AppointmentService, Booking, DoctorStats};
pub use doctor_service::DoctorService;
pub use patient_service::PatientService;

/// Returns the first record whose ID, as read by `get_id`, equals `id`.
pub fn find_by_id<T, F>(items: &[T], id: u32, get_id: F) -> Option<&T>
where
    F: Fn(&T) -> u32,
{
    items.iter().find(|item| get_id(item) == id)
}
