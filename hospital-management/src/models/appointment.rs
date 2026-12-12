use crate::{errors::HospitalError, traits::{DisplayInfo, Validatable}};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppointmentStatus { Scheduled, Completed, Cancelled }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Appointment {
    pub appointment_id: u32,
    pub patient_id: u32,
    pub doctor_id: u32,
    pub appointment_date: String,
    pub appointment_time: String,
    pub status: AppointmentStatus,
}

impl Appointment {
    pub fn new(appointment_id: u32, patient_id: u32, doctor_id: u32, date: impl Into<String>, time: impl Into<String>) -> Self {
        Self { appointment_id, patient_id, doctor_id, appointment_date: date.into(), appointment_time: time.into(), status: AppointmentStatus::Scheduled }
    }
}

impl DisplayInfo for Appointment {
    fn display_info(&self) {
        println!("Appointment #{} | Patient: {} | Doctor: {} | {} {} | {:?}", self.appointment_id, self.patient_id, self.doctor_id, self.appointment_date, self.appointment_time, self.status);
    }
}

impl Validatable for Appointment {
    fn validate(&self) -> Result<(), HospitalError> {
        if self.appointment_id == 0 || self.patient_id == 0 || self.doctor_id == 0 { return Err(HospitalError::InvalidInput("appointment, patient and doctor IDs must be greater than zero".into())); }
        if self.appointment_date.trim().is_empty() || self.appointment_time.trim().is_empty() { return Err(HospitalError::InvalidInput("appointment date and time are required".into())); }
        Ok(())
    }
}

