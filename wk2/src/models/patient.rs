use serde::{Deserialize, Serialize};

use crate::traits::{DisplayInfo, Validatable};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Gender {
    Male,
    Female,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PatientStatus {
    Active,
    Inactive,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Patient {
    pub patient_id: u32,
    pub name: String,
    pub age: u8,
    pub phone: String,
    pub gender: Gender,
    pub status: PatientStatus,
}

impl DisplayInfo for Patient {
    fn display_info(&self) {
        println!(
            "Patient #{} | {} | age {} | {:?} | phone {} | {:?}",
            self.patient_id, self.name, self.age, self.gender, self.phone, self.status
        );
    }
}

impl Validatable for Patient {
    fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("patient name cannot be empty".to_string());
        }
        if self.age > 130 {
            return Err("age must be between 0 and 130".to_string());
        }
        let digits = self.phone.strip_prefix('+').unwrap_or(&self.phone);
        if !(7..=15).contains(&digits.len()) || !digits.chars().all(|c| c.is_ascii_digit()) {
            return Err("phone must be 7 to 15 digits, optionally starting with +".to_string());
        }
        Ok(())
    }
}
