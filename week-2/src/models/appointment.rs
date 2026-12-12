use crate::errors::HospitalError;
use crate::traits::{Calculable, DisplayInfo, Validatable};
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AppointmentStatus {
    Scheduled,
    Completed,
    Cancelled,
}

impl fmt::Display for AppointmentStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppointmentStatus::Scheduled => write!(f, "Scheduled"),
            AppointmentStatus::Completed => write!(f, "Completed"),
            AppointmentStatus::Cancelled => write!(f, "Cancelled"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Appointment {
    pub appointment_id: u32,
    pub patient_id: u32,
    pub doctor_id: u32,
    pub appointment_date: String,
    pub appointment_time: String,
    pub status: AppointmentStatus,
}

impl Appointment {
    pub fn new(
        appointment_id: u32,
        patient_id: u32,
        doctor_id: u32,
        appointment_date: String,
        appointment_time: String,
    ) -> Self {
        Self {
            appointment_id,
            patient_id,
            doctor_id,
            appointment_date,
            appointment_time,
            status: AppointmentStatus::Scheduled,
        }
    }

    pub fn reschedule(&mut self, new_date: String, new_time: String) -> Result<(), HospitalError> {
        if self.status == AppointmentStatus::Completed {
            return Err(HospitalError::InvalidAppointment("Cannot reschedule a completed appointment".to_string()));
        }
        if self.status == AppointmentStatus::Cancelled {
            return Err(HospitalError::InvalidAppointment("Cannot reschedule a cancelled appointment".to_string()));
        }
        self.appointment_date = new_date;
        self.appointment_time = new_time;
        Ok(())
    }

    pub fn cancel(&mut self) -> Result<(), HospitalError> {
        if self.status == AppointmentStatus::Completed {
            return Err(HospitalError::InvalidAppointment("Cannot cancel a completed appointment".to_string()));
        }
        if self.status == AppointmentStatus::Cancelled {
            return Err(HospitalError::InvalidAppointment("Appointment is already cancelled".to_string()));
        }
        self.status = AppointmentStatus::Cancelled;
        Ok(())
    }

    pub fn complete(&mut self) -> Result<(), HospitalError> {
        if self.status == AppointmentStatus::Cancelled {
            return Err(HospitalError::InvalidAppointment("Cannot complete a cancelled appointment".to_string()));
        }
        if self.status == AppointmentStatus::Completed {
            return Err(HospitalError::InvalidAppointment("Appointment is already completed".to_string()));
        }
        self.status = AppointmentStatus::Completed;
        Ok(())
    }

    pub fn is_scheduled(&self) -> bool {
        self.status == AppointmentStatus::Scheduled
    }

    pub fn is_completed(&self) -> bool {
        self.status == AppointmentStatus::Completed
    }

    pub fn is_cancelled(&self) -> bool {
        self.status == AppointmentStatus::Cancelled
    }

    pub fn matches_slot(&self, doctor_id: u32, date: &str, time: &str) -> bool {
        self.doctor_id == doctor_id
            && self.appointment_date == date
            && self.appointment_time == time
            && self.is_scheduled()
    }
}

impl DisplayInfo for Appointment {
    fn display_info(&self) {
        println!(
            "Appointment ID: {} | Patient ID: {} | Doctor ID: {} | Date: {} | Time: {} | Status: {}",
            self.appointment_id, self.patient_id, self.doctor_id, self.appointment_date, self.appointment_time, self.status
        );
    }
}

impl Validatable for Appointment {
    fn validate(&self) -> Result<(), String> {
        if self.appointment_date.trim().is_empty() {
            return Err("Appointment date cannot be empty".to_string());
        }
        if self.appointment_time.trim().is_empty() {
            return Err("Appointment time cannot be empty".to_string());
        }
        Ok(())
    }
}

impl Calculable for Appointment {
    fn calculate_fee(&self) -> f64 {
        0.0
    }
}