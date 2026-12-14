use serde::{Deserialize, Serialize};

use crate::traits::{Calculable, DisplayInfo, Validatable};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Doctor {
    pub doctor_id: u32,
    pub name: String,
    pub specialization: String,
    pub consultation_fee: f64,
    pub availability: bool,
}

impl DisplayInfo for Doctor {
    fn display_info(&self) {
        println!(
            "Doctor #{} | {} | {} | fee {:.2} | {}",
            self.doctor_id,
            self.name,
            self.specialization,
            self.consultation_fee,
            if self.availability {
                "Available"
            } else {
                "Unavailable"
            }
        );
    }
}

impl Validatable for Doctor {
    fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("doctor name cannot be empty".to_string());
        }
        if self.specialization.trim().is_empty() {
            return Err("specialization cannot be empty".to_string());
        }
        // `is_finite` rejects NaN and infinity, which parse as valid f64 values.
        if !self.consultation_fee.is_finite() || self.consultation_fee < 0.0 {
            return Err("consultation fee must be a number, zero or more".to_string());
        }
        Ok(())
    }
}

impl Calculable for Doctor {
    fn calculate_fee(&self) -> f64 {
        self.consultation_fee
    }
}
