use serde::{Deserialize, Serialize};

use crate::traits::{Calculable, DisplayInfo, Validatable};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AppointmentStatus {
    Scheduled,
    Completed,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Appointment {
    pub appointment_id: u32,
    pub patient_id: u32,
    pub doctor_id: u32,
    /// `YYYY-MM-DD`
    pub appointment_date: String,
    /// `HH:MM`, 24-hour clock
    pub appointment_time: String,
    pub status: AppointmentStatus,
    /// The doctor's fee when the appointment was booked, so that a later fee
    /// change does not alter past revenue.
    pub fee: f64,
}

impl DisplayInfo for Appointment {
    fn display_info(&self) {
        println!(
            "Appointment #{} | patient {} | doctor {} | {} {} | {:?} | fee {:.2}",
            self.appointment_id,
            self.patient_id,
            self.doctor_id,
            self.appointment_date,
            self.appointment_time,
            self.status,
            self.fee
        );
    }
}

impl Validatable for Appointment {
    fn validate(&self) -> Result<(), String> {
        validate_date(&self.appointment_date)?;
        validate_time(&self.appointment_time)?;
        if !self.fee.is_finite() || self.fee < 0.0 {
            return Err("fee must be a number, zero or more".to_string());
        }
        Ok(())
    }
}

impl Calculable for Appointment {
    /// A cancelled appointment is not charged.
    fn calculate_fee(&self) -> f64 {
        match self.status {
            AppointmentStatus::Scheduled | AppointmentStatus::Completed => self.fee,
            AppointmentStatus::Cancelled => 0.0,
        }
    }
}

/// True if `value` has the shape of `pattern`, where `0` stands for any digit.
/// Fixed widths mean one slot can only be written one way.
fn matches_pattern(value: &str, pattern: &str) -> bool {
    value.len() == pattern.len()
        && value.bytes().zip(pattern.bytes()).all(|(v, p)| {
            if p == b'0' {
                v.is_ascii_digit()
            } else {
                v == p
            }
        })
}

/// Accepts a real calendar date written as `YYYY-MM-DD`.
pub fn validate_date(date: &str) -> Result<(), String> {
    let error = || format!("'{date}' is not a valid date (use YYYY-MM-DD)");
    if !matches_pattern(date, "0000-00-00") {
        return Err(error());
    }
    let number = |range: std::ops::Range<usize>| date[range].parse::<u32>().map_err(|_| error());
    let (year, month, day) = (number(0..4)?, number(5..7)?, number(8..10)?);

    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days_in_month = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return Err(error()),
    };
    if (1..=days_in_month).contains(&day) {
        Ok(())
    } else {
        Err(error())
    }
}

/// Accepts a 24-hour time written as `HH:MM`.
pub fn validate_time(time: &str) -> Result<(), String> {
    // With the shape checked, comparing the two-digit text compares the numbers.
    if matches_pattern(time, "00:00") && &time[0..2] <= "23" && &time[3..5] <= "59" {
        Ok(())
    } else {
        Err(format!("'{time}' is not a valid time (use HH:MM, 24-hour)"))
    }
}
