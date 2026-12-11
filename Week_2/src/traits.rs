
use crate::models::{Patient, Doctor, Appointment};

pub trait DisplayInfo {
    fn display_info(&self);
}

pub trait Validatable {
    fn validate(&self) -> Result<(), String>;
}

pub trait Calculable {
    fn calculate_fee(&self) -> f64;
}

impl DisplayInfo for Patient {
    fn display_info(&self) {
        println!("Patient ID: {}", self.patient_id);
        println!("Name: {}", self.name);
        println!("Age: {}", self.age);
        println!("Phone: {}", self.phone);
        println!("Gender: {:?}", self.gender);
        println!("Status: {:?}", self.status);
    }
}

impl DisplayInfo for Doctor {
    fn display_info(&self) {
        println!("Doctor ID: {}", self.doctor_id);
        println!("Name: {}", self.name);
        println!("Specialization: {}", self.specialization);
        println!("Consultation Fee: {}", self.consultation_fee);
        println!("Available: {}", self.availability);
    }
}

impl DisplayInfo for Appointment {
    fn display_info(&self) {
        println!("Appointment ID: {}", self.appointment_id);
        println!("Patient ID: {}", self.patient_id);
        println!("Doctor ID: {}", self.doctor_id);
        println!("Date: {}", self.appointment_date);
        println!("Time: {}", self.appointment_time);
        println!("Status: {:?}", self.status);
    }
}

// Patient validation
impl Validatable for Patient {
    fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("Patient name cannot be empty".to_string());
        }

        if self.age == 0 {
            return Err("Patient age must be greater than zero".to_string());
        }

        if self.phone.trim().is_empty() {
            return Err("Phone number cannot be empty".to_string());
        }

        Ok(())
    }
}

// Doctor validation
impl Validatable for Doctor {
    fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("Doctor name cannot be empty".to_string());
        }

        if self.specialization.trim().is_empty() {
            return Err("Specialization cannot be empty".to_string());
        }

        if !self.consultation_fee.is_finite()
            || self.consultation_fee < 0.0
        {
            return Err("Invalid consultation fee".to_string());
        }

        Ok(())
    }
}

// Appointment validation
impl Validatable for Appointment {
    fn validate(&self) -> Result<(), String> {
        if self.patient_id == 0 || self.doctor_id == 0 {
            return Err("Invalid patient or doctor ID".to_string());
        }

        if self.appointment_date.trim().is_empty() {
            return Err("Appointment date cannot be empty".to_string());
        }

        if self.appointment_time.trim().is_empty() {
            return Err("Appointment time cannot be empty".to_string());
        }

        Ok(())
    }
}

// Fee calculation
impl Calculable for Doctor {
    fn calculate_fee(&self) -> f64 {
        self.consultation_fee
    }
}
