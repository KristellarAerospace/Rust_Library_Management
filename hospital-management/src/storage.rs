use crate::models::{Appointment, Doctor, Patient};

/// In-memory repository storing patients, doctors, and appointments.
#[derive(Debug, Default)]
pub struct HospitalStorage {
    pub patients: Vec<Patient>,
    pub doctors: Vec<Doctor>,
    pub appointments: Vec<Appointment>,
}

impl HospitalStorage {
    pub fn new() -> Self {
        Self::default()
    }
}

/// Generic search helper to find an immutable record by its numeric ID.
pub fn find_by_id<T, F>(items: &[T], id: u32, get_id: F) -> Option<&T>
where
    F: Fn(&T) -> u32,
{
    items.iter().find(|item| get_id(item) == id)
}

/// Generic search helper to find a mutable record by its numeric ID.
pub fn find_by_id_mut<T, F>(items: &mut [T], id: u32, get_id: F) -> Option<&mut T>
where
    F: Fn(&T) -> u32,
{
    items.iter_mut().find(|item| get_id(item) == id)
}
