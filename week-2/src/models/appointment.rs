//! The appointment record and its status enum. The status rules themselves
//! (what can move to what) live in `appointment_service`, not here.

use crate::traits::{DisplayInfo, Validatable};

/// `Scheduled` is the only state with a way out. `Completed` and `Cancelled` are final.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppointmentStatus {
    Scheduled,
    Completed,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Appointment {
    pub appointment_id: u32,
    pub patient_id: u32,
    pub doctor_id: u32,
    /// `YYYY-MM-DD`. I keep it zero-padded so plain string order is date order.
    pub appointment_date: String,
    /// `HH:MM` in 24-hour time, zero-padded for the same reason.
    pub appointment_time: String,
    pub status: AppointmentStatus,
}

impl Appointment {
    /// Builds a `Scheduled` appointment with trimmed date and time.
    pub fn new(
        appointment_id: u32,
        patient_id: u32,
        doctor_id: u32,
        date: &str,
        time: &str,
    ) -> Self {
        Self {
            appointment_id,
            patient_id,
            doctor_id,
            appointment_date: date.trim().into(),
            appointment_time: time.trim().into(),
            status: AppointmentStatus::Scheduled,
        }
    }
}

/// Splits `s` on `sep` and returns the numbers if each part has exactly the
/// digit count in `lens`. I check the exact width, not just "is a number",
/// because "9:5" and "09:05" have to be the same slot or the double-booking
/// check could be dodged.
fn fixed_digits(s: &str, sep: char, lens: &[usize]) -> Option<Vec<u32>> {
    let parts: Vec<&str> = s.split(sep).collect();
    let ok = parts.len() == lens.len()
        && parts
            .iter()
            .zip(lens)
            .all(|(p, &n)| p.len() == n && p.bytes().all(|b| b.is_ascii_digit()));
    // Each part is at most 4 ASCII digits here, so `parse` cannot fail.
    ok.then(|| parts.iter().map(|p| p.parse().unwrap_or(0)).collect())
}

impl Validatable for Appointment {
    fn validate(&self) -> Result<(), String> {
        if self.appointment_id == 0 {
            return Err("appointment ID must be a positive number".into());
        }
        // shortcut: day is only checked against 1..=31, not the real month length; pull in `chrono` if that matters.
        let date = fixed_digits(&self.appointment_date, '-', &[4, 2, 2]);
        if !matches!(date.as_deref(), Some(&[_, m, d]) if (1..=12).contains(&m) && (1..=31).contains(&d))
        {
            return Err(format!(
                "date '{}' must be YYYY-MM-DD",
                self.appointment_date
            ));
        }
        let time = fixed_digits(&self.appointment_time, ':', &[2, 2]);
        if !matches!(time.as_deref(), Some(&[h, m]) if h < 24 && m < 60) {
            return Err(format!(
                "time '{}' must be HH:MM (24-hour)",
                self.appointment_time
            ));
        }
        Ok(())
    }
}

impl Appointment {
    /// Column titles for `display_info` rows, kept beside the row format.
    pub const HEADER: &str = "ID    Patient  Doctor  Date        Time   Status";
}

impl DisplayInfo for Appointment {
    fn display_info(&self) {
        println!(
            "{:<5} {:<8} {:<7} {}  {}  {:?}",
            self.appointment_id,
            self.patient_id,
            self.doctor_id,
            self.appointment_date,
            self.appointment_time,
            self.status
        );
    }
}
