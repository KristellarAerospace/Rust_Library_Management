use crate::models::{Appointment, Doctor, Patient};

#[derive(Debug, Default)]
pub struct Hospital {
    pub patients: Vec<Patient>,
    pub doctors: Vec<Doctor>,
    pub appointments: Vec<Appointment>,
}

impl Hospital {
    pub fn new() -> Self { Self::default() }
}
