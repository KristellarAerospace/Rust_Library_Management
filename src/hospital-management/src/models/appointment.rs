use crate::traits::{DisplayInfo, Validatable};

#[derive(Debug, PartialEq)]
pub enum AppointmentStatus {
    Scheduled,
    Completed,
    Cancelled,
}

pub struct Appointment {
    pub appointment_id: u32,
    pub patient_id: u32,
    pub doctor_id: u32,
    pub appointment_date: String,
    pub appointment_time: String,
    pub status: AppointmentStatus,
}

impl DisplayInfo for Appointment {
    fn display_info(&self) {
        println!("ID: {} | Patient: {} | Doctor: {} | Date: {} | Time: {} | Status: {:?}",
            self.appointment_id, self.patient_id, self.doctor_id, self.appointment_date,
            self.appointment_time, self.status);
    }
}

pub fn validate_slot(date: &str, time: &str) -> Result<(), String> {
    let d: Vec<&str> = date.split('-').collect();
    let t: Vec<&str> = time.split(':').collect();
    if d.len() != 3 || t.len() != 2 || d[0].len() != 4 || d[1].len() != 2 || d[2].len() != 2 || t[0].len() != 2 || t[1].len() != 2 {
        return Err(String::from("Use YYYY-MM-DD and HH:MM"));
    }
    for part in d.iter().chain(t.iter()) {
        if !part.chars().all(|c| c.is_ascii_digit()) {
            return Err(String::from("Use numeric date and time"));
        }
    }
    let year = d[0].parse::<u32>().unwrap_or(0);
    let month = d[1].parse::<u32>().unwrap_or(0);
    let day = d[2].parse::<u32>().unwrap_or(0);
    let hour = t[0].parse::<u32>().unwrap_or(24);
    let minute = t[1].parse::<u32>().unwrap_or(60);
    let days = match month {
        4 | 6 | 9 | 11 => 30,
        2 => {
            if year % 400 == 0 || (year % 4 == 0 && year % 100 != 0) { 29 } else { 28 }
        }
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        _ => 0,
    };
    if year == 0 || day == 0 || day > days || hour > 23 || minute > 59 {
        return Err(String::from("Invalid date or time"));
    }
    Ok(())
}

impl Validatable for Appointment {
    fn validate(&self) -> Result<(), String> {
        if self.appointment_id == 0 || self.patient_id == 0 || self.doctor_id == 0 {
            return Err(String::from("IDs must be greater than zero"));
        }
        validate_slot(&self.appointment_date, &self.appointment_time)
    }
}
