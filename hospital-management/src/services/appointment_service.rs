use crate::{errors::HospitalError, models::{Appointment, AppointmentStatus, PatientStatus}, storage::Hospital, traits::{Calculable, Validatable}};
use super::find_by_id;

impl Hospital {
    pub fn book_appointment(&mut self, appointment: Appointment) -> Result<(), HospitalError> {
        appointment.validate()?;
        if find_by_id(&self.appointments, appointment.appointment_id, |a| a.appointment_id).is_some() { return Err(HospitalError::DuplicateAppointmentId); }
        let patient = self.patients.iter().find(|p| p.patient_id == appointment.patient_id).ok_or(HospitalError::PatientNotFound)?;
        if patient.status != PatientStatus::Active { return Err(HospitalError::PatientInactive); }
        let doctor = self.doctors.iter().find(|d| d.doctor_id == appointment.doctor_id).ok_or(HospitalError::DoctorNotFound)?;
        if !doctor.availability { return Err(HospitalError::DoctorUnavailable); }
        let occupied = self.appointments.iter().any(|a| a.doctor_id == appointment.doctor_id && a.appointment_date == appointment.appointment_date && a.appointment_time == appointment.appointment_time && a.status == AppointmentStatus::Scheduled);
        if occupied { return Err(HospitalError::SlotAlreadyBooked); }
        self.appointments.push(appointment);
        Ok(())
    }

    pub fn reschedule_appointment(&mut self, id: u32, date: String, time: String) -> Result<(), HospitalError> {
        let index = self.appointments.iter().position(|a| a.appointment_id == id).ok_or(HospitalError::AppointmentNotFound)?;
        if self.appointments[index].status != AppointmentStatus::Scheduled { return Err(HospitalError::InvalidAppointment); }
        if date.trim().is_empty() || time.trim().is_empty() { return Err(HospitalError::InvalidInput("date and time are required".into())); }
        let doctor_id = self.appointments[index].doctor_id;
        let occupied = self.appointments.iter().enumerate().any(|(i, a)| i != index && a.doctor_id == doctor_id && a.appointment_date == date && a.appointment_time == time && a.status == AppointmentStatus::Scheduled);
        if occupied { return Err(HospitalError::SlotAlreadyBooked); }
        self.appointments[index].appointment_date = date;
        self.appointments[index].appointment_time = time;
        Ok(())
    }

    pub fn cancel_appointment(&mut self, id: u32) -> Result<(), HospitalError> {
        let appointment = self.appointments.iter_mut().find(|a| a.appointment_id == id).ok_or(HospitalError::AppointmentNotFound)?;
        if appointment.status != AppointmentStatus::Scheduled { return Err(HospitalError::InvalidAppointment); }
        appointment.status = AppointmentStatus::Cancelled;
        Ok(())
    }

    pub fn complete_appointment(&mut self, id: u32) -> Result<(), HospitalError> {
        let appointment = self.appointments.iter_mut().find(|a| a.appointment_id == id).ok_or(HospitalError::AppointmentNotFound)?;
        if appointment.status != AppointmentStatus::Scheduled { return Err(HospitalError::InvalidAppointment); }
        appointment.status = AppointmentStatus::Completed;
        Ok(())
    }

    pub fn appointments_for_patient(&self, patient_id: u32) -> Vec<&Appointment> { self.appointments.iter().filter(|a| a.patient_id == patient_id).collect() }
    pub fn appointments_for_doctor(&self, doctor_id: u32) -> Vec<&Appointment> { self.appointments.iter().filter(|a| a.doctor_id == doctor_id).collect() }
    pub fn completed_appointments(&self) -> Vec<&Appointment> { self.appointments.iter().filter(|a| a.status == AppointmentStatus::Completed).collect() }
    pub fn cancelled_appointments(&self) -> Vec<&Appointment> { self.appointments.iter().filter(|a| a.status == AppointmentStatus::Cancelled).collect() }
    pub fn completed_count(&self) -> usize { self.appointments.iter().filter(|a| a.status == AppointmentStatus::Completed).count() }

    pub fn completed_revenue(&self) -> f64 {
        self.appointments.iter().filter(|a| a.status == AppointmentStatus::Completed).map(|a| {
            self.doctors.iter().find(|d| d.doctor_id == a.doctor_id).map(|d| d.calculate_fee()).unwrap_or(0.0)
        }).fold(0.0, |total, fee| total + fee)
    }

    pub fn daily_report(&self, date: &str) -> Vec<&Appointment> {
        self.appointments.iter().filter(|a| a.appointment_date == date).collect()
    }

    pub fn appointment_ids_for_doctor(&self, doctor_id: u32) -> Vec<u32> {
        self.appointments.iter().filter(|a| a.doctor_id == doctor_id).map(|a| a.appointment_id).collect()
    }
}
