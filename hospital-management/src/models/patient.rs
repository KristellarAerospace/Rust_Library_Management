use std::fmt;

use crate::traits::{DisplayInfo, Validatable};

/// Represents a patient's gender using a fixed domain enum.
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

impl Gender {
    /// Parses a gender string (case-insensitive) into a `Gender` variant.
    pub fn from_str_input(input: &str) -> Result<Self, String> {
        match input.trim().to_ascii_lowercase().as_str() {
            "male" | "m" => Ok(Gender::Male),
            "female" | "f" => Ok(Gender::Female),
            "other" | "o" => Ok(Gender::Other),
            _ => Err(format!(
                "Invalid gender '{}'. Expected Male, Female, or Other.",
                input.trim()
            )),
        }
    }
}

/// Represents whether a patient is currently active or deactivated.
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

impl PatientStatus {
    /// Parses a patient status string (case-insensitive) into `PatientStatus`.
    pub fn from_str_input(input: &str) -> Result<Self, String> {
        match input.trim().to_ascii_lowercase().as_str() {
            "active" => Ok(PatientStatus::Active),
            "inactive" => Ok(PatientStatus::Inactive),
            _ => Err(format!(
                "Invalid patient status '{}'. Expected Active or Inactive.",
                input.trim()
            )),
        }
    }
}

/// Core patient entity registered in the hospital system.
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
    /// Creates a new `Active` patient with trimmed string fields.
    pub fn new(patient_id: u32, name: String, age: u8, phone: String, gender: Gender) -> Self {
        Self {
            patient_id,
            name: name.trim().to_string(),
            age,
            phone: phone.trim().to_string(),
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
        let phone = self.phone.trim();
        if phone.is_empty() {
            return Err("Patient phone number cannot be empty.".to_string());
        }
        let valid_chars = phone
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '+' | '-' | ' ' | '(' | ')'));
        let digit_count = phone.chars().filter(|c| c.is_ascii_digit()).count();
        if !valid_chars || !(7..=15).contains(&digit_count) {
            return Err(
                "Patient phone number must contain 7 to 15 digits and only valid phone characters."
                    .to_string(),
            );
        }
        Ok(())
    }
}
