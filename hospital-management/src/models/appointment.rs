use std::fmt;

use crate::models::doctor::Doctor;
use crate::traits::{Calculable, DisplayInfo, Validatable};

/// Represents the lifecycle state of an appointment.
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

impl AppointmentStatus {
    /// Parses an appointment status string (case-insensitive) into `AppointmentStatus`.
    pub fn from_str_input(input: &str) -> Result<Self, String> {
        match input.trim().to_ascii_lowercase().as_str() {
            "scheduled" => Ok(AppointmentStatus::Scheduled),
            "completed" => Ok(AppointmentStatus::Completed),
            "cancelled" => Ok(AppointmentStatus::Cancelled),
            _ => Err(format!(
                "Invalid appointment status '{}'. Expected Scheduled, Completed, or Cancelled.",
                input.trim()
            )),
        }
    }
}

/// Core appointment entity linking a patient and a doctor at a specific date and time slot.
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
    /// Creates a new `Scheduled` appointment with trimmed date and time strings.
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
            appointment_date: appointment_date.trim().to_string(),
            appointment_time: appointment_time.trim().to_string(),
            status: AppointmentStatus::Scheduled,
        }
    }

    /// Validates date (`YYYY-MM-DD`) and time (`HH:MM`) formats.
    pub fn validate_slot_format(date: &str, time: &str) -> Result<(), String> {
        validate_date(date.trim())?;
        validate_time(time.trim())?;
        Ok(())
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
        Self::validate_slot_format(&self.appointment_date, &self.appointment_time)
    }
}

/// Pairing of an appointment and its assigned doctor so `Calculable` can compute
/// the appointment fee based on the doctor's consultation fee and appointment status.
pub struct BillableAppointment<'a> {
    pub appointment: &'a Appointment,
    pub doctor: &'a Doctor,
}

impl<'a> Calculable for BillableAppointment<'a> {
    fn calculate_fee(&self) -> f64 {
        match self.appointment.status {
            AppointmentStatus::Cancelled => 0.0,
            AppointmentStatus::Scheduled | AppointmentStatus::Completed => {
                self.doctor.calculate_fee()
            }
        }
    }
}

fn validate_date(date: &str) -> Result<(), String> {
    let parts: Vec<&str> = date.split('-').collect();
    if parts.len() != 3 || parts[0].len() != 4 || parts[1].len() != 2 || parts[2].len() != 2 {
        return Err("Appointment date must follow YYYY-MM-DD format (e.g., 2026-12-15).".to_string());
    }

    let year: u32 = parts[0]
        .parse()
        .map_err(|_| "Appointment year must be numeric.".to_string())?;
    let month: u32 = parts[1]
        .parse()
        .map_err(|_| "Appointment month must be numeric.".to_string())?;
    let day: u32 = parts[2]
        .parse()
        .map_err(|_| "Appointment day must be numeric.".to_string())?;

    if year < 1900 || !(1..=12).contains(&month) {
        return Err("Appointment date has an invalid year or month.".to_string());
    }

    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            let is_leap = (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0);
            if is_leap { 29 } else { 28 }
        }
        _ => unreachable!(),
    };

    if !(1..=max_day).contains(&day) {
        return Err("Appointment day is out of range for the given month.".to_string());
    }

    Ok(())
}

fn validate_time(time: &str) -> Result<(), String> {
    let parts: Vec<&str> = time.split(':').collect();
    if parts.len() != 2 || parts[0].len() != 2 || parts[1].len() != 2 {
        return Err("Appointment time must follow HH:MM 24-hour format (e.g., 09:30).".to_string());
    }

    let hour: u32 = parts[0]
        .parse()
        .map_err(|_| "Appointment hour must be numeric.".to_string())?;
    let minute: u32 = parts[1]
        .parse()
        .map_err(|_| "Appointment minute must be numeric.".to_string())?;

    if hour > 23 || minute > 59 {
        return Err("Appointment time must be between 00:00 and 23:59.".to_string());
    }

    Ok(())
}
