use crate::traits::{Calculable, DisplayInfo, Validatable};

/// Core doctor entity in the hospital system.
#[derive(Debug, Clone, PartialEq)]
pub struct Doctor {
    pub doctor_id: u32,
    pub name: String,
    pub specialization: String,
    pub consultation_fee: f64,
    pub availability: bool,
}

impl Doctor {
    /// Creates a new doctor record with trimmed text fields.
    pub fn new(
        doctor_id: u32,
        name: String,
        specialization: String,
        consultation_fee: f64,
        availability: bool,
    ) -> Self {
        Self {
            doctor_id,
            name: name.trim().to_string(),
            specialization: specialization.trim().to_string(),
            consultation_fee,
            availability,
        }
    }
}

impl DisplayInfo for Doctor {
    fn display_info(&self) {
        let status_label = if self.availability {
            "Available"
        } else {
            "Unavailable"
        };
        println!(
            "Doctor [ID: {}] | Name: {} | Specialization: {} | Fee: ${:.2} | Availability: {}",
            self.doctor_id, self.name, self.specialization, self.consultation_fee, status_label
        );
    }
}

impl Validatable for Doctor {
    fn validate(&self) -> Result<(), String> {
        if self.doctor_id == 0 {
            return Err("Doctor ID must be greater than 0.".to_string());
        }
        if self.name.trim().is_empty() {
            return Err("Doctor name cannot be empty.".to_string());
        }
        if self.specialization.trim().is_empty() {
            return Err("Doctor specialization cannot be empty.".to_string());
        }
        if !self.consultation_fee.is_finite() || self.consultation_fee < 0.0 {
            return Err("Consultation fee must be a valid non-negative number.".to_string());
        }
        Ok(())
    }
}

impl Calculable for Doctor {
    fn calculate_fee(&self) -> f64 {
        self.consultation_fee
    }
}
