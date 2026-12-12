
use crate::models::appointment::Appointment;
use crate::models::doctor::Doctor;
use crate::models::patient::Patient;

// DisplayInfo
pub trait DisplayInfo {
    fn display_info(&self);
}

// Validatable
pub trait Validatable {
    fn validate(&self) -> Result<(), String>;
}

// Calculable
pub trait Calculable {
    fn calculate_fee(&self) -> f64;
}

// PATIENT IMPLEMENTATIONS

impl DisplayInfo for Patient {
    fn display_info(&self) {
        println!(
            "Patient ID: {}, Name: {}, Age: {}, Phone: {}, Gender: {:?}, Status: {:?}",
            self.patient_id,
            self.name,
            self.age,
            self.phone,
            self.gender,
            self.status
        );
    }
}

impl Validatable for Patient {
    fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("Patient name cannot be empty".to_string());
        }

        if self.age == 0 {
            return Err("Patient age must be greater than zero".to_string());
        }

        if self.phone.len() != 10 || !self.phone.chars().all(|c| c.is_ascii_digit()) {
            return Err("Phone number must contain exactly 10 digits".to_string());
        }

        Ok(())
    }
}

// DOCTOR IMPLEMENTATIONS

impl DisplayInfo for Doctor {
    fn display_info(&self) {
        println!(
            "Doctor ID: {}, Name: {}, Specialization: {}, Fee: {:.2}, Available: {}",
            self.doctor_id,
            self.name,
            self.specialization,
            self.consultation_fee,
            self.availability
        );
    }
}

impl Validatable for Doctor {
    fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("Doctor name cannot be empty".to_string());
        }

        if self.specialization.trim().is_empty() {
            return Err("Doctor specialization cannot be empty".to_string());
        }

        if !self.consultation_fee.is_finite() || self.consultation_fee < 0.0 {
            return Err("Consultation fee must be a valid non-negative number".to_string());
        }

        Ok(())
    }
}

impl Calculable for Doctor {
    fn calculate_fee(&self) -> f64 {
        self.consultation_fee
    }
}

// APPOINTMENT IMPLEMENTATIONS 

impl DisplayInfo for Appointment {
    fn display_info(&self) {
        println!(
            "Appointment ID: {}, Patient ID: {}, Doctor ID: {}, Date: {}, Time: {}, Status: {:?}",
            self.appointment_id,
            self.patient_id,
            self.doctor_id,
            self.date,
            self.time,
            self.status
        );
    }
}

impl Validatable for Appointment {
    fn validate(&self) -> Result<(), String> {
        if self.appointment_id == 0 {
            return Err("Appointment ID cannot be zero".to_string());
        }

        if self.patient_id == 0 {
            return Err("Patient ID cannot be zero".to_string());
        }

        if self.doctor_id == 0 {
            return Err("Doctor ID cannot be zero".to_string());
        }

        if self.date.trim().is_empty() {
            return Err("Appointment date cannot be empty".to_string());
        }

        if self.time.trim().is_empty() {
            return Err("Appointment time cannot be empty".to_string());
        }

        Ok(())
    }
}
