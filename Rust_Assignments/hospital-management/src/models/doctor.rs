use crate::traits::{DisplayInfo, Validatable, Calculable};

pub struct Doctor {
    pub doctor_id: u32,
    pub name: String,
    pub specialization: String,
    pub consultation_fee: f64,
    pub availability: bool,
}

impl DisplayInfo for Doctor {
    fn display_info(&self) {
        println!("ID: {} | Name: {} | Specialization: {} | Fee: {:.2} | Available: {}",
            self.doctor_id, self.name, self.specialization, self.consultation_fee, self.availability);
    }
}

impl Validatable for Doctor {
    fn validate(&self) -> Result<(), String> {
        if self.doctor_id == 0 || self.name.trim().is_empty() || self.specialization.trim().is_empty() {
            return Err(String::from("Enter a valid ID, name and specialization"));
        }
        if !self.consultation_fee.is_finite() || self.consultation_fee < 0.0 {
            return Err(String::from("Enter a valid consultation fee"));
        }
        Ok(())
    }
}

impl Calculable for Doctor {
    fn calculate_fee(&self) -> f64 {
        self.consultation_fee
    }
}
