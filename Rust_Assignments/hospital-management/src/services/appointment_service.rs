use crate::errors::HospitalError;
use crate::models::appointment::{Appointment, AppointmentStatus, validate_slot};
use crate::models::patient::PatientStatus;
use crate::storage::{Hospital, find_by_id};
use crate::traits::{Validatable, Calculable};

impl Hospital {
    pub fn search_appointment(&self, id: u32) -> Option<&Appointment> {
        find_by_id(&self.appointments, id, |a| a.appointment_id)
    }

    fn check_booking(&self, patient_id: u32, doctor_id: u32, date: &str, time: &str, skip_id: u32) -> Result<(), HospitalError> {
        let patient = self.search_patient(patient_id).ok_or(HospitalError::PatientNotFound)?;
        if patient.status == PatientStatus::Inactive {
            return Err(HospitalError::PatientInactive);
        }
        let doctor = self.search_doctor(doctor_id).ok_or(HospitalError::DoctorNotFound)?;
        if !doctor.availability {
            return Err(HospitalError::DoctorUnavailable);
        }
        for a in &self.appointments {
            if a.appointment_id != skip_id && a.doctor_id == doctor_id && a.appointment_date == date && a.appointment_time == time && a.status != AppointmentStatus::Cancelled {
                return Err(HospitalError::SlotAlreadyBooked);
            }
        }
        Ok(())
    }

    pub fn book_appointment(&mut self, mut appointment: Appointment) -> Result<(), HospitalError> {
        appointment.validate().map_err(HospitalError::InvalidInput)?;
        if self.search_appointment(appointment.appointment_id).is_some() {
            return Err(HospitalError::DuplicateId);
        }
        self.check_booking(appointment.patient_id, appointment.doctor_id, &appointment.appointment_date, &appointment.appointment_time, 0)?;
        appointment.status = AppointmentStatus::Scheduled;
        self.appointments.push(appointment);
        Ok(())
    }

    pub fn reschedule_appointment(&mut self, id: u32, date: String, time: String) -> Result<(), HospitalError> {
        let appointment = self.search_appointment(id).ok_or(HospitalError::AppointmentNotFound)?;
        if appointment.status != AppointmentStatus::Scheduled {
            return Err(HospitalError::InvalidAppointment);
        }
        validate_slot(&date, &time).map_err(HospitalError::InvalidInput)?;
        self.check_booking(appointment.patient_id, appointment.doctor_id, &date, &time, id)?;
        for a in &mut self.appointments {
            if a.appointment_id == id {
                a.appointment_date = date;
                a.appointment_time = time;
                return Ok(());
            }
        }
        Err(HospitalError::AppointmentNotFound)
    }

    pub fn cancel_appointment(&mut self, id: u32) -> Result<(), HospitalError> {
        for a in &mut self.appointments {
            if a.appointment_id == id {
                if a.status != AppointmentStatus::Scheduled {
                    return Err(HospitalError::InvalidAppointment);
                }
                a.status = AppointmentStatus::Cancelled;
                return Ok(());
            }
        }
        Err(HospitalError::AppointmentNotFound)
    }

    pub fn complete_appointment(&mut self, id: u32) -> Result<(), HospitalError> {
        for a in &mut self.appointments {
            if a.appointment_id == id {
                if a.status != AppointmentStatus::Scheduled {
                    return Err(HospitalError::InvalidAppointment);
                }
                a.status = AppointmentStatus::Completed;
                return Ok(());
            }
        }
        Err(HospitalError::AppointmentNotFound)
    }

    pub fn appointments_by_patient(&self, id: u32) -> Vec<&Appointment> {
        self.appointments.iter().filter(|a| a.patient_id == id).collect()
    }

    pub fn appointments_by_doctor(&self, id: u32) -> Vec<&Appointment> {
        self.appointments.iter().filter(|a| a.doctor_id == id).collect()
    }

    pub fn appointments_by_date(&self, date: &str) -> Vec<&Appointment> {
        self.appointments.iter().filter(|a| a.appointment_date == date).collect()
    }

    pub fn appointments_by_status(&self, status: AppointmentStatus) -> Vec<&Appointment> {
        self.appointments.iter().filter(|a| a.status == status).collect()
    }

    pub fn total_revenue(&self) -> f64 {
        self.appointments.iter()
            .filter(|a| a.status == AppointmentStatus::Completed)
            .map(|a| match self.search_doctor(a.doctor_id) {
                Some(doctor) => doctor.calculate_fee(),
                None => 0.0,
            })
            .fold(0.0, |total, fee| total + fee)
    }
}
