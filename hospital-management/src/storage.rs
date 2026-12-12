use crate::{errors::HospitalError, models::*, services::{appointment_service, doctor_service, patient_service}};
use crate::traits::Calculable;

pub struct Hospital {
    pub patients: Vec<Patient>,
    pub doctors: Vec<Doctor>,
    pub appointments: Vec<Appointment>,
}
impl Default for Hospital {
    fn default() -> Self { Self { patients: vec![], doctors: vec![], appointments: vec![] } }
}
impl Hospital {
    pub fn register_patient(&mut self, p: Patient) -> Result<(), HospitalError> { patient_service::register(&mut self.patients, p) }
    pub fn deactivate_patient(&mut self, id: u32) -> Result<(), HospitalError> { patient_service::deactivate(&mut self.patients, id) }
    pub fn add_doctor(&mut self, d: Doctor) -> Result<(), HospitalError> { doctor_service::add(&mut self.doctors, d) }
    pub fn book_appointment(&mut self, a: Appointment) -> Result<(), HospitalError> {
        appointment_service::book(&mut self.appointments, &self.patients, &self.doctors, a)
    }
    pub fn cancel_appointment(&mut self, id: u32) -> Result<(), HospitalError> { appointment_service::cancel(&mut self.appointments, id) }
    pub fn complete_appointment(&mut self, id: u32) -> Result<(), HospitalError> { appointment_service::complete(&mut self.appointments, id) }
    pub fn reschedule_appointment(&mut self, id: u32, date: String, time: String) -> Result<(), HospitalError> {
        appointment_service::reschedule(&mut self.appointments, id, date, time)
    }
    pub fn completed_count(&self) -> usize {
        self.appointments.iter().filter(|a| a.status == AppointmentStatus::Completed).count()
    }
    pub fn cancelled_appointments(&self) -> Vec<&Appointment> {
        self.appointments.iter().filter(|a| a.status == AppointmentStatus::Cancelled).collect()
    }
    pub fn completed_revenue(&self) -> f64 {
        self.appointments.iter().filter(|a| a.status == AppointmentStatus::Completed)
            .filter_map(|a| self.doctors.iter().find(|d| d.doctor_id == a.doctor_id))
            .fold(0.0, |total, doctor| total + doctor.calculate_fee())
    }
    pub fn daily_report(&self, date: &str) -> Vec<&Appointment> {
        self.appointments.iter().filter(|a| a.appointment_date == date).collect()
    }
}
pub fn find_by_id<T, F>(items: &[T], id: u32, get_id: F) -> Option<&T>
where F: Fn(&T) -> u32 {
    items.iter().find(|item| get_id(item) == id)
}
