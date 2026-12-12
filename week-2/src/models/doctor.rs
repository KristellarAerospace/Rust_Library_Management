use crate::traits::{DisplayInfo, Validatable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Doctor {
    pub doctor_id: u32,
    pub name: String,
    pub specialization: String,
    pub consultation_fee: f64,
    pub availability: bool,
}

impl Doctor {
    pub fn new(doctor_id: u32, name: String, specialization: String, consultation_fee: f64) -> Self {
        Self {
            doctor_id,
            name,
            specialization,
            consultation_fee,
            availability: true,
        }
    }

    pub fn set_availability(&mut self, available: bool) {
        self.availability = available;
    }

    pub fn is_available(&self) -> bool {
        self.availability
    }

    pub fn update_info(&mut self, name: Option<String>, specialization: Option<String>, consultation_fee: Option<f64>) {
        if let Some(name) = name {
            self.name = name;
        }
        if let Some(specialization) = specialization {
            self.specialization = specialization;
        }
        if let Some(fee) = consultation_fee {
            self.consultation_fee = fee;
        }
    }
}

impl DisplayInfo for Doctor {
    fn display_info(&self) {
        println!(
            "Doctor ID: {} | Name: {} | Specialization: {} | Fee: ${:.2} | Available: {}",
            self.doctor_id, self.name, self.specialization, self.consultation_fee, self.availability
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
        if self.consultation_fee < 0.0 {
            return Err("Consultation fee cannot be negative".to_string());
        }
        Ok(())
    }
}