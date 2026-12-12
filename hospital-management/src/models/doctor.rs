use crate::{errors::HospitalError, traits::{Calculable, DisplayInfo, Validatable}};

#[derive(Debug, Clone, PartialEq)]
pub struct Doctor {
    pub doctor_id: u32,
    pub name: String,
    pub specialization: String,
    pub consultation_fee: f64,
    pub availability: bool,
}

impl Doctor {
    pub fn new(doctor_id: u32, name: impl Into<String>, specialization: impl Into<String>, consultation_fee: f64) -> Self {
        Self { doctor_id, name: name.into(), specialization: specialization.into(), consultation_fee, availability: true }
    }
}

impl DisplayInfo for Doctor {
    fn display_info(&self) {
        println!("Doctor #{} | {} | {} | Fee: {:.2} | Available: {}", self.doctor_id, self.name, self.specialization, self.consultation_fee, self.availability);
    }
}

impl Validatable for Doctor {
    fn validate(&self) -> Result<(), HospitalError> {
        if self.doctor_id == 0 { return Err(HospitalError::InvalidInput("doctor ID must be greater than zero".into())); }
        if self.name.trim().is_empty() || self.specialization.trim().is_empty() { return Err(HospitalError::InvalidInput("doctor name and specialization are required".into())); }
        if !self.consultation_fee.is_finite() || self.consultation_fee < 0.0 { return Err(HospitalError::InvalidInput("consultation fee must be a valid non-negative number".into())); }
        Ok(())
    }
}

impl Calculable for Doctor {
    fn calculate_fee(&self) -> f64 { self.consultation_fee }
}
