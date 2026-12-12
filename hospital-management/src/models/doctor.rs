use crate::traits::{Calculable, DisplayInfo, Validatable};

#[derive(Debug, Clone)]
pub struct Doctor {
    pub doctor_id: u32,
    pub name: String,
    pub specialization: String,
    pub consultation_fee: f64,
    pub availability: bool,
}
impl Validatable for Doctor {
    fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() { return Err("Doctor name is required".into()); }
        if self.specialization.trim().is_empty() { return Err("Specialization is required".into()); }
        if !self.consultation_fee.is_finite() || self.consultation_fee < 0.0 { return Err("Fee must be a valid non-negative number".into()); }
        Ok(())
    }
}
impl DisplayInfo for Doctor {
    fn display_info(&self) {
        println!("Doctor #{} | {} | {} | fee {:.2} | available: {}", self.doctor_id, self.name, self.specialization, self.consultation_fee, self.availability);
    }
}
impl Calculable for Doctor {
    fn calculate_fee(&self) -> f64 { self.consultation_fee }
}
