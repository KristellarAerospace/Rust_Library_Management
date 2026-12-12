use std::fmt;

use crate::models::doctor::Doctor;
use crate::models::patient::Patient;
use crate::storage::HasId;
use crate::traits::{Calculable, DisplayInfo, Validatable};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AppointmentStatus {
    Scheduled,
    Completed,
    Cancelled,
}

impl fmt::Display for AppointmentStatus {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let text = match self {
            AppointmentStatus::Scheduled => "Scheduled",
            AppointmentStatus::Completed => "Completed",
            AppointmentStatus::Cancelled => "Cancelled",
        };
        write!(f, "{}", text)
    }
}

#[derive(Debug, Clone)]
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
        appointment_date: &str,
        appointment_time: &str,
    ) -> Appointment {
        Appointment {
            appointment_id,
            patient_id,
            doctor_id,
            appointment_date: appointment_date.trim().to_string(),
            appointment_time: appointment_time.trim().to_string(),
            status: AppointmentStatus::Scheduled,
        }
    }
}

pub fn is_valid_date(date: &str) -> bool {
    let parts: Vec<&str> = date.split('-').collect();
    if parts.len() != 3 {
        return false;
    }
    if parts[0].len() != 4 || parts[1].len() != 2 || parts[2].len() != 2 {
        return false;
    }
    if !parts.iter().all(|p| p.chars().all(|c| c.is_ascii_digit())) {
        return false;
    }
    match (
        parts[0].parse::<u32>(),
        parts[1].parse::<u32>(),
        parts[2].parse::<u32>(),
    ) {
        (Ok(year), Ok(month), Ok(day)) => {
            year >= 2000 && (1..=12).contains(&month) && (1..=31).contains(&day)
        }
        _ => false,
    }
}

pub fn is_valid_time(time: &str) -> bool {
    let parts: Vec<&str> = time.split(':').collect();
    if parts.len() != 2 || parts[0].len() != 2 || parts[1].len() != 2 {
        return false;
    }
    if !parts.iter().all(|p| p.chars().all(|c| c.is_ascii_digit())) {
        return false;
    }
    match (parts[0].parse::<u32>(), parts[1].parse::<u32>()) {
        (Ok(hour), Ok(minute)) => hour < 24 && minute < 60,
        _ => false,
    }
}

pub fn status_filter(status: AppointmentStatus) -> Box<dyn Fn(&Appointment) -> bool> {
    Box::new(move |appointment: &Appointment| appointment.status == status)
}

impl HasId for Appointment {
    fn id(&self) -> u32 {
        self.appointment_id
    }
}

impl DisplayInfo for Appointment {
    fn display_info(&self) {
        println!(
            "Appointment #{} | Patient ID: {} | Doctor ID: {} | {} {} | {}",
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
        if !is_valid_date(&self.appointment_date) {
            return Err("Date must be in YYYY-MM-DD format.".to_string());
        }
        if !is_valid_time(&self.appointment_time) {
            return Err("Time must be in HH:MM (24-hour) format.".to_string());
        }
        Ok(())
    }
}

pub struct AppointmentDetail<'a> {
    pub appointment: &'a Appointment,
    pub patient: &'a Patient,
    pub doctor: &'a Doctor,
}

impl<'a> DisplayInfo for AppointmentDetail<'a> {
    fn display_info(&self) {
        println!(
            "Appointment #{} | Patient: {} (ID {}) | Doctor: {} ({}) | {} {} | {} | Fee: {:.2}",
            self.appointment.appointment_id,
            self.patient.name,
            self.patient.patient_id,
            self.doctor.name,
            self.doctor.specialization,
            self.appointment.appointment_date,
            self.appointment.appointment_time,
            self.appointment.status,
            self.calculate_fee()
        );
    }
}

impl<'a> Calculable for AppointmentDetail<'a> {
    fn calculate_fee(&self) -> f64 {
        match self.appointment.status {
            AppointmentStatus::Cancelled => 0.0,
            _ => self.doctor.calculate_fee(),
        }
    }
}
