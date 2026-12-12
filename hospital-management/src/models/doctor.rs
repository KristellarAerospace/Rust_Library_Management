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
    pub fn new(
        doctor_id: u32,
        name: String,
        specialization: String,
        consultation_fee: f64,
        availability: bool,
    ) -> Self {
        Self {
            doctor_id,
            name,
            specialization,
            consultation_fee,
            availability,
        }
    }
}

impl DisplayInfo for Doctor {
    fn display_info(&self) {
        let availability_text = if self.availability {
            "Available"
        } else {
            "Unavailable"
        };
        println!(
            "Doctor [ID: {}] | Name: {} | Specialization: {} | Fee: {:.2} | Status: {}",
            self.doctor_id,
            self.name,
            self.specialization,
            self.consultation_fee,
            availability_text
        );
    }
}

impl Validatable for Doctor {
    fn validate(&self) -> Result<(), String> {
        if self.doctor_id == 0 {
            return Err(String::from("Doctor ID must be greater than zero."));
        }
        if self.name.trim().is_empty() {
            return Err(String::from("Doctor name cannot be empty."));
        }
        if self.specialization.trim().is_empty() {
            return Err(String::from("Doctor specialization cannot be empty."));
        }
        if !self.consultation_fee.is_finite() || self.consultation_fee <= 0.0 {
            return Err(String::from(
                "Consultation fee must be a positive finite number.",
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
