//! The doctor record. It's the only model that implements `Calculable`,
//! because the doctor is what sets the consultation fee.

use crate::traits::{Calculable, DisplayInfo, Validatable};

#[derive(Debug, Clone, PartialEq)]
pub struct Doctor {
    pub doctor_id: u32,
    pub name: String,
    pub specialization: String,
    pub consultation_fee: f64,
    /// `false` blocks new bookings. Existing appointments stay as they are.
    pub availability: bool,
}

impl Doctor {
    /// Builds an available doctor with trimmed text. Validation happens when
    /// the record is added or updated, same as for patients.
    pub fn new(doctor_id: u32, name: &str, specialization: &str, consultation_fee: f64) -> Self {
        Self {
            doctor_id,
            name: name.trim().into(),
            specialization: specialization.trim().into(),
            consultation_fee,
            availability: true,
        }
    }
}

impl Validatable for Doctor {
    fn validate(&self) -> Result<(), String> {
        if self.doctor_id == 0 {
            return Err("doctor ID must be a positive number".into());
        }
        if self.name.is_empty() || self.specialization.is_empty() {
            return Err("doctor name and specialization cannot be empty".into());
        }
        // `is_finite` also rejects NaN, and NaN would silently poison the revenue fold.
        if !self.consultation_fee.is_finite() || self.consultation_fee < 0.0 {
            return Err(format!(
                "fee {} must be zero or more",
                self.consultation_fee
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

impl Doctor {
    /// Column titles for `display_info` rows, kept beside the row format.
    pub const HEADER: &str = "ID    Name                 Specialization          Fee  Available";
}

impl DisplayInfo for Doctor {
    fn display_info(&self) {
        let available = if self.availability { "yes" } else { "no" };
        println!(
            "{:<5} {:<20} {:<16} {:>10.2}  {available}",
            self.doctor_id, self.name, self.specialization, self.consultation_fee
        );
    }
}
