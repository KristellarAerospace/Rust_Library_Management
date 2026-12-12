use std::fmt;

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
            return Err(String::from("Appointment ID must be greater than zero."));
        }
        if self.patient_id == 0 {
            return Err(String::from("Patient ID must be greater than zero."));
        }
        if self.doctor_id == 0 {
            return Err(String::from("Doctor ID must be greater than zero."));
        }
        if self.appointment_date.trim().is_empty() {
            return Err(String::from("Appointment date cannot be empty."));
        }
        if self.appointment_time.trim().is_empty() {
            return Err(String::from("Appointment time cannot be empty."));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct BillableAppointment {
    pub appointment: Appointment,
    pub consultation_fee: f64,
}

impl BillableAppointment {
    pub fn new(appointment: Appointment, consultation_fee: f64) -> Self {
        Self {
            appointment,
            consultation_fee,
        }
    }
}

impl Calculable for BillableAppointment {
    fn calculate_fee(&self) -> f64 {
        match self.appointment.status {
            AppointmentStatus::Completed | AppointmentStatus::Scheduled => self.consultation_fee,
            AppointmentStatus::Cancelled => 0.0,
        }
    }
}

impl DisplayInfo for BillableAppointment {
    fn display_info(&self) {
        println!(
            "Appointment [ID: {}] | Patient ID: {} | Doctor ID: {} | Date: {} | Time: {} | Status: {} | Fee: {:.2}",
            self.appointment.appointment_id,
            self.appointment.patient_id,
            self.appointment.doctor_id,
            self.appointment.appointment_date,
            self.appointment.appointment_time,
            self.appointment.status,
            self.calculate_fee()
        );
    }
}
