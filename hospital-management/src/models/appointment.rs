use std::fmt;

use crate::errors::{HospitalError, HospitalResult};
use crate::traits::{DisplayInfo, Validatable};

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
    /// Creates a new scheduled appointment with trimmed date and time fields.
    pub fn new(
        appointment_id: u32,
        patient_id: u32,
        doctor_id: u32,
        appointment_date: impl Into<String>,
        appointment_time: impl Into<String>,
    ) -> Self {
        Self {
            appointment_id,
            patient_id,
            doctor_id,
            appointment_date: appointment_date.into().trim().to_string(),
            appointment_time: appointment_time.into().trim().to_string(),
            status: AppointmentStatus::Scheduled,
        }
    }

    /// Returns true if this appointment currently occupies its doctor's time slot.
    pub fn occupies_slot(&self) -> bool {
        self.status != AppointmentStatus::Cancelled
    }
}

impl DisplayInfo for Appointment {
    fn display_info(&self) -> String {
        format!(
            "Appointment [ID: {}] | Patient ID: {} | Doctor ID: {} | Date: {} | Time: {} | Status: {}",
            self.appointment_id,
            self.patient_id,
            self.doctor_id,
            self.appointment_date,
            self.appointment_time,
            self.status
        )
    }
}

impl fmt::Display for Appointment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.display_info())
    }
}

impl Validatable for Appointment {
    fn validate(&self) -> HospitalResult<()> {
        if self.appointment_id == 0 {
            return Err(HospitalError::InvalidInput(
                "Appointment ID must be greater than 0.".to_string(),
            ));
        }

        if self.patient_id == 0 {
            return Err(HospitalError::InvalidInput(
                "Patient ID must be greater than 0.".to_string(),
            ));
        }

        if self.doctor_id == 0 {
            return Err(HospitalError::InvalidInput(
                "Doctor ID must be greater than 0.".to_string(),
            ));
        }

        if !is_valid_date(&self.appointment_date) {
            return Err(HospitalError::InvalidInput(
                "Appointment date must be a valid calendar date in YYYY-MM-DD format.".to_string(),
            ));
        }

        if !is_valid_time(&self.appointment_time) {
            return Err(HospitalError::InvalidInput(
                "Appointment time must be a valid 24-hour time in HH:MM format.".to_string(),
            ));
        }

        Ok(())
    }
}

/// Validates a calendar date string in `YYYY-MM-DD` format.
pub fn is_valid_date(date: &str) -> bool {
    let trimmed = date.trim();
    let parts: Vec<&str> = trimmed.split('-').collect();
    if parts.len() != 3 || parts[0].len() != 4 || parts[1].len() != 2 || parts[2].len() != 2 {
        return false;
    }

    let (Ok(year), Ok(month), Ok(day)) = (
        parts[0].parse::<u32>(),
        parts[1].parse::<u32>(),
        parts[2].parse::<u32>(),
    ) else {
        return false;
    };

    if year < 1900 || !(1..=12).contains(&month) || day == 0 {
        return false;
    }

    let is_leap = (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0);
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap => 29,
        2 => 28,
        _ => return false,
    };

    day <= max_day
}

/// Validates a 24-hour time string in `HH:MM` format.
pub fn is_valid_time(time: &str) -> bool {
    let trimmed = time.trim();
    let parts: Vec<&str> = trimmed.split(':').collect();
    if parts.len() != 2 || parts[0].len() != 2 || parts[1].len() != 2 {
        return false;
    }

    let (Ok(hour), Ok(minute)) = (parts[0].parse::<u32>(), parts[1].parse::<u32>()) else {
        return false;
    };

    hour <= 23 && minute <= 59
}
