use std::fmt;
use std::str::FromStr;

use crate::errors::{HospitalError, HospitalResult};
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

impl FromStr for Gender {
    type Err = HospitalError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        match input.trim().to_ascii_lowercase().as_str() {
            "m" | "male" => Ok(Gender::Male),
            "f" | "female" => Ok(Gender::Female),
            "o" | "other" => Ok(Gender::Other),
            _ => Err(HospitalError::InvalidInput(
                "Gender must be Male (M), Female (F), or Other (O).".to_string(),
            )),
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
    /// Creates a new active patient with normalized text fields.
    pub fn new(
        patient_id: u32,
        name: impl Into<String>,
        age: u8,
        phone: impl Into<String>,
        gender: Gender,
    ) -> Self {
        Self {
            patient_id,
            name: name.into().trim().to_string(),
            age,
            phone: phone.into().trim().to_string(),
            gender,
            status: PatientStatus::Active,
        }
    }

    pub fn is_active(&self) -> bool {
        self.status == PatientStatus::Active
    }
}

impl DisplayInfo for Patient {
    fn display_info(&self) -> String {
        format!(
            "Patient [ID: {}] | Name: {} | Age: {} | Gender: {} | Phone: {} | Status: {}",
            self.patient_id, self.name, self.age, self.gender, self.phone, self.status
        )
    }
}

impl fmt::Display for Patient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.display_info())
    }
}

impl Validatable for Patient {
    fn validate(&self) -> HospitalResult<()> {
        if self.patient_id == 0 {
            return Err(HospitalError::InvalidInput(
                "Patient ID must be greater than 0.".to_string(),
            ));
        }

        if self.name.trim().is_empty() {
            return Err(HospitalError::InvalidInput(
                "Patient name cannot be empty.".to_string(),
            ));
        }

        if self.age == 0 || self.age > 150 {
            return Err(HospitalError::InvalidInput(
                "Patient age must be between 1 and 150.".to_string(),
            ));
        }

        validate_phone(&self.phone)?;

        Ok(())
    }
}

fn validate_phone(phone: &str) -> HospitalResult<()> {
    let trimmed = phone.trim();
    if trimmed.is_empty() {
        return Err(HospitalError::InvalidInput(
            "Patient phone number cannot be empty.".to_string(),
        ));
    }

    let valid_chars = trimmed
        .chars()
        .all(|c| c.is_ascii_digit() || matches!(c, '+' | '-' | ' ' | '(' | ')'));
    let digit_count = trimmed.chars().filter(|c| c.is_ascii_digit()).count();

    if !valid_chars || !(7..=15).contains(&digit_count) {
        return Err(HospitalError::InvalidInput(
            "Phone number must contain 7 to 15 digits and only valid phone symbols.".to_string(),
        ));
    }

    Ok(())
}
