
use crate::traits::{DisplayInfo, Validatable};


// Enum representing appointment status
#[derive(Debug, Clone, PartialEq)]
pub enum AppointmentStatus {
    Scheduled,
    Completed,
    Cancelled,
}


// Appointment structure
#[derive(Debug, Clone)]
pub struct Appointment {
    pub appointment_id: u32,
    pub patient_id: u32,
    pub doctor_id: u32,
    pub appointment_date: String,
    pub appointment_time: String,
    pub status: AppointmentStatus,
}


// Implementation of DisplayInfo trait
impl DisplayInfo for Appointment {
    fn display_info(&self) {
        println!("-----------------------------------");
        println!("        APPOINTMENT DETAILS        ");
        println!("-----------------------------------");

        println!("Appointment ID : {}", self.appointment_id);
        println!("Patient ID     : {}", self.patient_id);
        println!("Doctor ID      : {}", self.doctor_id);
        println!("Date           : {}", self.appointment_date);
        println!("Time           : {}", self.appointment_time);
        println!("Status         : {:?}", self.status);

        println!("-----------------------------------");
    }
}


// Implementation of Validatable trait
impl Validatable for Appointment {
    fn validate(&self) -> Result<(), String> {

        // Validate appointment ID
        if self.appointment_id == 0 {
            return Err("Appointment ID cannot be zero.".to_string());
        }

        // Validate patient ID
        if self.patient_id == 0 {
            return Err("Patient ID cannot be zero.".to_string());
        }

        // Validate doctor ID
        if self.doctor_id == 0 {
            return Err("Doctor ID cannot be zero.".to_string());
        }

        // Validate appointment date
        if self.appointment_date.trim().is_empty() {
            return Err("Appointment date cannot be empty.".to_string());
        }

        // Validate appointment time
        if self.appointment_time.trim().is_empty() {
            return Err("Appointment time cannot be empty.".to_string());
        }

        Ok(())
    }
}
