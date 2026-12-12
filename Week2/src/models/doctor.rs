
use crate::traits::{Calculable, DisplayInfo, Validatable};


// Doctor structure
#[derive(Debug, Clone)]
pub struct Doctor {
    pub doctor_id: u32,
    pub name: String,
    pub specialization: String,
    pub consultation_fee: f64,
    pub availability: bool,
}


// Implementation of DisplayInfo trait
impl DisplayInfo for Doctor {
    fn display_info(&self) {
        println!("-----------------------------------");
        println!("           DOCTOR DETAILS          ");
        println!("-----------------------------------");

        println!("Doctor ID          : {}", self.doctor_id);
        println!("Name               : {}", self.name);
        println!("Specialization     : {}", self.specialization);
        println!("Consultation Fee   : {:.2}", self.consultation_fee);

        let status = if self.availability {
            "Available"
        } else {
            "Unavailable"
        };

        println!("Availability       : {}", status);

        println!("-----------------------------------");
    }
}


// Implementation of Validatable trait
impl Validatable for Doctor {
    fn validate(&self) -> Result<(), String> {

        // Validate doctor ID
        if self.doctor_id == 0 {
            return Err("Doctor ID cannot be zero.".to_string());
        }

        // Validate doctor name
        if self.name.trim().is_empty() {
            return Err("Doctor name cannot be empty.".to_string());
        }

        // Validate specialization
        if self.specialization.trim().is_empty() {
            return Err("Doctor specialization cannot be empty.".to_string());
        }

        // Validate consultation fee
        if !self.consultation_fee.is_finite()
            || self.consultation_fee < 0.0
        {
            return Err(
                "Consultation fee must be a valid non-negative number.".to_string()
            );
        }

        Ok(())
    }
}


// Implementation of Calculable trait
impl Calculable for Doctor {
    fn calculate_fee(&self) -> f64 {
        self.consultation_fee
    }
}
