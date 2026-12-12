use crate::models::patient::Patient;
use crate::models::doctor::Doctor;
use crate::models::appointment::Appointment;

pub struct Hospital {
    pub patients: Vec<Patient>,
    pub doctors: Vec<Doctor>,
    pub appointments: Vec<Appointment>,
}

impl Hospital {
    pub fn new() -> Self {
        Self {
            patients: Vec::new(),
            doctors: Vec::new(),
            appointments: Vec::new(),
        }
    }
}

pub fn find_by_id<T, F>(items: &[T], id: u32, get_id: F) -> Option<&T>
where
    F: Fn(&T) -> u32,
{
    items.iter().find(|item| get_id(item) == id)
}
