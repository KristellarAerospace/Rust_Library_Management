use crate::storage::HasId;
use crate::traits::{Calculable, DisplayInfo, Validatable};

#[derive(Debug, Clone)]
pub struct Doctor {
    pub doctor_id: u32,
    pub name: String,
    pub specialization: String,
    pub consultation_fee: f64,
    pub availability: bool,
}

impl Doctor {
    pub fn new(
        doctor_id: u32,
        name: &str,
        specialization: &str,
        consultation_fee: f64,
        availability: bool,
    ) -> Doctor {
        Doctor {
            doctor_id,
            name: name.trim().to_string(),
            specialization: specialization.trim().to_string(),
            consultation_fee,
            availability,
        }
    }
}

impl HasId for Doctor {
    fn id(&self) -> u32 {
        self.doctor_id
    }
}

impl DisplayInfo for Doctor {
    fn display_info(&self) {
        let availability = if self.availability {
            "Available"
        } else {
            "Not available"
        };
        println!(
            "Doctor #{} | {} | {} | Fee: {:.2} | {}",
            self.doctor_id, self.name, self.specialization, self.consultation_fee, availability
        );
    }
}

impl Validatable for Doctor {
    fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("Doctor name cannot be empty.".to_string());
        }
        if self.specialization.trim().is_empty() {
            return Err("Specialization cannot be empty.".to_string());
        }
        if !self.consultation_fee.is_finite() || self.consultation_fee <= 0.0 {
            return Err("Consultation fee must be greater than zero.".to_string());
        }
        Ok(())
    }
}

impl Calculable for Doctor {
    fn calculate_fee(&self) -> f64 {
        self.consultation_fee
    }
}
