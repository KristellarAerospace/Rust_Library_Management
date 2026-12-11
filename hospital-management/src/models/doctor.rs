use std::fmt;

use crate::errors::{HospitalError, HospitalResult};
use crate::traits::{Calculable, DisplayInfo, Validatable};

#[derive(Debug, Clone, PartialEq)]
pub struct Doctor {
    pub doctor_id: u32,
    pub name: String,
    pub specialization: String,
    pub consultation_fee: f64,
    pub availability: bool,
}

impl Doctor {
    /// Creates a new doctor with trimmed text fields.
    pub fn new(
        doctor_id: u32,
        name: impl Into<String>,
        specialization: impl Into<String>,
        consultation_fee: f64,
        availability: bool,
    ) -> Self {
        Self {
            doctor_id,
            name: name.into().trim().to_string(),
            specialization: specialization.into().trim().to_string(),
            consultation_fee,
            availability,
        }
    }
}

impl DisplayInfo for Doctor {
    fn display_info(&self) -> String {
        let status = if self.availability {
            "Available"
        } else {
            "Unavailable"
        };
        format!(
            "Doctor [ID: {}] | Name: {} | Specialization: {} | Fee: ${:.2} | Status: {}",
            self.doctor_id, self.name, self.specialization, self.consultation_fee, status
        )
    }
}

impl fmt::Display for Doctor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.display_info())
    }
}

impl Validatable for Doctor {
    fn validate(&self) -> HospitalResult<()> {
        if self.doctor_id == 0 {
            return Err(HospitalError::InvalidInput(
                "Doctor ID must be greater than 0.".to_string(),
            ));
        }

        if self.name.trim().is_empty() {
            return Err(HospitalError::InvalidInput(
                "Doctor name cannot be empty.".to_string(),
            ));
        }

        if self.specialization.trim().is_empty() {
            return Err(HospitalError::InvalidInput(
                "Doctor specialization cannot be empty.".to_string(),
            ));
        }

        if !self.consultation_fee.is_finite() || self.consultation_fee <= 0.0 {
            return Err(HospitalError::InvalidInput(
                "Consultation fee must be a positive finite number.".to_string(),
            ));
        }

        Ok(())
    }
}

impl Calculable for Doctor {
    fn calculate_fee(&self) -> f64 {
        self.consultation_fee
    }
}
