use crate::traits::{DisplayInfo, Validatable};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppointmentStatus { Scheduled, Completed, Cancelled }

#[derive(Debug, Clone)]
pub struct Appointment {
    pub appointment_id: u32,
    pub patient_id: u32,
    pub doctor_id: u32,
    pub appointment_date: String,
    pub appointment_time: String,
    pub status: AppointmentStatus,
}
impl Validatable for Appointment {
    fn validate(&self) -> Result<(), String> {
        if self.appointment_date.trim().is_empty() { return Err("Appointment date is required".into()); }
        if self.appointment_time.trim().is_empty() { return Err("Appointment time is required".into()); }
        Ok(())
    }
}
impl DisplayInfo for Appointment {
    fn display_info(&self) {
        println!("Appointment #{} | patient {} | doctor {} | {} {} | {:?}", self.appointment_id, self.patient_id, self.doctor_id, self.appointment_date, self.appointment_time, self.status);
    }
}
