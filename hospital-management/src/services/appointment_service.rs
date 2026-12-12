use crate::{errors::HospitalError, models::{Appointment, AppointmentStatus, Doctor, Patient, PatientStatus}};
use crate::traits::Validatable;

pub fn book(appointments: &mut Vec<Appointment>, patients: &[Patient], doctors: &[Doctor], appointment: Appointment) -> Result<(), HospitalError> {
    appointment.validate().map_err(HospitalError::InvalidInput)?;
    if appointments.iter().any(|a| a.appointment_id == appointment.appointment_id) { return Err(HospitalError::DuplicateAppointmentId); }
    let patient = patients.iter().find(|p| p.patient_id == appointment.patient_id).ok_or(HospitalError::PatientNotFound)?;
    if patient.status != PatientStatus::Active { return Err(HospitalError::PatientInactive); }
    let doctor = doctors.iter().find(|d| d.doctor_id == appointment.doctor_id).ok_or(HospitalError::DoctorNotFound)?;
    if !doctor.availability { return Err(HospitalError::DoctorUnavailable); }
    let occupied = appointments.iter().any(|a| a.doctor_id == appointment.doctor_id
        && a.appointment_date == appointment.appointment_date
        && a.appointment_time == appointment.appointment_time
        && a.status == AppointmentStatus::Scheduled);
    if occupied { return Err(HospitalError::SlotAlreadyBooked); }
    appointments.push(appointment);
    Ok(())
}
pub fn cancel(items: &mut [Appointment], id: u32) -> Result<(), HospitalError> {
    let a = items.iter_mut().find(|a| a.appointment_id == id).ok_or(HospitalError::AppointmentNotFound)?;
    if a.status != AppointmentStatus::Scheduled { return Err(HospitalError::InvalidAppointment); }
    a.status = AppointmentStatus::Cancelled;
    Ok(())
}
pub fn complete(items: &mut [Appointment], id: u32) -> Result<(), HospitalError> {
    let a = items.iter_mut().find(|a| a.appointment_id == id).ok_or(HospitalError::AppointmentNotFound)?;
    if a.status != AppointmentStatus::Scheduled { return Err(HospitalError::InvalidAppointment); }
    a.status = AppointmentStatus::Completed;
    Ok(())
}
pub fn reschedule(items: &mut [Appointment], id: u32, date: String, time: String) -> Result<(), HospitalError> {
    let current = items.iter().find(|a| a.appointment_id == id).ok_or(HospitalError::AppointmentNotFound)?;
    if current.status != AppointmentStatus::Scheduled { return Err(HospitalError::InvalidAppointment); }
    if items.iter().any(|a| a.appointment_id != id && a.doctor_id == current.doctor_id
        && a.appointment_date == date && a.appointment_time == time && a.status == AppointmentStatus::Scheduled) {
        return Err(HospitalError::SlotAlreadyBooked);
    }
    let a = items.iter_mut().find(|a| a.appointment_id == id).ok_or(HospitalError::AppointmentNotFound)?;
    a.appointment_date = date;
    a.appointment_time = time;
    Ok(())
}
