pub mod appointment_service;
pub mod doctor_service;
pub mod patient_service;

/// Generic ID lookup shared by patient, doctor and appointment records.
pub fn find_by_id<T, F>(items: &[T], id: u32, get_id: F) -> Option<&T>
where
    F: Fn(&T) -> u32,
{
    items.iter().find(|item| get_id(item) == id)
}
