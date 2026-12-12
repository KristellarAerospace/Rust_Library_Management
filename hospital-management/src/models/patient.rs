use std::fmt;

use crate::traits::{DisplayInfo, Validatable};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gender {
    Male,
    Female,
    Other,
}

impl fmt::Display for Gender {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Gender::Male => write!(f, "Male"),
            Gender::Female => write!(f, "Female"),
            Gender::Other => write!(f, "Other"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PatientStatus {
    Active,
    Inactive,
}

impl fmt::Display for PatientStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PatientStatus::Active => write!(f, "Active"),
            PatientStatus::Inactive => write!(f, "Inactive"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Patient {
    pub patient_id: u32,
    pub name: String,
    pub age: u8,
    pub phone: String,
    pub gender: Gender,
    pub status: PatientStatus,
}

impl Patient {
    pub fn new(
        patient_id: u32,
        name: String,
        age: u8,
        phone: String,
        gender: Gender,
    ) -> Self {
        Self {
            patient_id,
            name,
            age,
            phone,
            gender,
            status: PatientStatus::Active,
        }
    }
}

impl DisplayInfo for Patient {
    fn display_info(&self) {
        println!(
            "Patient [ID: {}] | Name: {} | Age: {} | Gender: {} | Phone: {} | Status: {}",
            self.patient_id, self.name, self.age, self.gender, self.phone, self.status
        );
    }
}

impl Validatable for Patient {
    fn validate(&self) -> Result<(), String> {
        if self.patient_id == 0 {
            return Err("Patient ID must be greater than 0.".to_string());
        }
        if self.name.trim().is_empty() {
            return Err("Patient name cannot be empty.".to_string());
        }
        if self.age == 0 || self.age > 130 {
            return Err("Patient age must be between 1 and 130.".to_string());
        }
        let digit_count = self.phone.chars().filter(|c| c.is_ascii_digit()).count();
        if self.phone.trim().is_empty() || digit_count < 7 {
            return Err("Patient phone number must contain at least 7 digits.".to_string());
        }
        Ok(())
    }
}
