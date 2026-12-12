use std::fmt;

use crate::models::Doctor;
use crate::traits::{Calculable, DisplayInfo, Validatable};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
}

impl DisplayInfo for Appointment {
    fn display_info(&self) {
        println!(
            "Appointment [ID: {}] | Patient ID: {} | Doctor ID: {} | Date: {} | Time: {} | Status: {}",
            self.appointment_id,
            self.patient_id,
            self.doctor_id,
            self.appointment_date,
            self.appointment_time,
            self.status
        );
    }
}

impl Validatable for Appointment {
    fn validate(&self) -> Result<(), String> {
        if self.appointment_id == 0 {
            return Err("Appointment ID must be greater than 0.".to_string());
        }
        if self.patient_id == 0 {
            return Err("Patient ID must be greater than 0.".to_string());
        }
        if self.doctor_id == 0 {
            return Err("Doctor ID must be greater than 0.".to_string());
        }
        if self.appointment_date.trim().is_empty() {
            return Err("Appointment date cannot be empty.".to_string());
        }
        if self.appointment_time.trim().is_empty() {
            return Err("Appointment time cannot be empty.".to_string());
        }
        Ok(())
    }
}

/// Pairs an appointment with its assigned doctor so fees can be calculated via `Calculable`.
pub struct AppointmentFeeView<'a> {
    pub appointment: &'a Appointment,
    pub doctor: &'a Doctor,
}

impl<'a> AppointmentFeeView<'a> {
    pub fn new(appointment: &'a Appointment, doctor: &'a Doctor) -> Self {
        Self { appointment, doctor }
    }
}

impl Calculable for AppointmentFeeView<'_> {
    fn calculate_fee(&self) -> f64 {
        match self.appointment.status {
            AppointmentStatus::Cancelled => 0.0,
            AppointmentStatus::Scheduled | AppointmentStatus::Completed => {
                self.doctor.calculate_fee()
            }
        }
    }
}

impl DisplayInfo for AppointmentFeeView<'_> {
    fn display_info(&self) {
        println!(
            "Appointment [ID: {}] | Patient ID: {} | Dr. {} (ID: {}) | {} {} | Status: {} | Fee: ${:.2}",
            self.appointment.appointment_id,
            self.appointment.patient_id,
            self.doctor.name,
            self.doctor.doctor_id,
            self.appointment.appointment_date,
            self.appointment.appointment_time,
            self.appointment.status,
            self.calculate_fee()
        );
    }
}
