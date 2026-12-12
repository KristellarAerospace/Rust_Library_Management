
use crate::models::{Appointment, Doctor, Patient};


// Central storage structure for the hospital system
#[derive(Debug, Default)]
pub struct HospitalStorage {
    pub patients: Vec<Patient>,
    pub doctors: Vec<Doctor>,
    pub appointments: Vec<Appointment>,
}


// Generic function to search records by ID
pub fn find_by_id<T, F>(
    items: &[T],
    id: u32,
    get_id: F,
) -> Option<&T>
where
    F: Fn(&T) -> u32,
{
    items.iter().find(|item| get_id(item) == id)
}
