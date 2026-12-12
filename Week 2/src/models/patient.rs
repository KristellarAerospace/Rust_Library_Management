use std::fmt;

use crate::storage::HasId;
use crate::traits::{DisplayInfo, Validatable};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Gender {
    Male,
    Female,
    Other,
}

impl Gender {
    pub fn from_text(text: &str) -> Option<Gender> {
        match text.trim().to_lowercase().as_str() {
            "m" | "male" => Some(Gender::Male),
            "f" | "female" => Some(Gender::Female),
            "o" | "other" => Some(Gender::Other),
            _ => None,
        }
    }
}

impl fmt::Display for Gender {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let text = match self {
            Gender::Male => "Male",
            Gender::Female => "Female",
            Gender::Other => "Other",
        };
        write!(f, "{}", text)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PatientStatus {
    Active,
    Inactive,
}

impl fmt::Display for PatientStatus {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let text = match self {
            PatientStatus::Active => "Active",
            PatientStatus::Inactive => "Inactive",
        };
        write!(f, "{}", text)
    }
}

#[derive(Debug, Clone)]
pub struct Patient {
    pub patient_id: u32,
    pub name: String,
    pub age: u8,
    pub phone: String,
    pub gender: Gender,
    pub status: PatientStatus,
}

impl Patient {
    pub fn new(patient_id: u32, name: &str, age: u8, phone: &str, gender: Gender) -> Patient {
        Patient {
            patient_id,
            name: name.trim().to_string(),
            age,
            phone: phone.trim().to_string(),
            gender,
            status: PatientStatus::Active,
        }
    }

    pub fn is_active(&self) -> bool {
        self.status == PatientStatus::Active
    }
}

fn is_valid_phone(phone: &str) -> bool {
    phone.len() == 10 && phone.chars().all(|c| c.is_ascii_digit())
}

impl HasId for Patient {
    fn id(&self) -> u32 {
        self.patient_id
    }
}

impl DisplayInfo for Patient {
    fn display_info(&self) {
        println!(
            "Patient #{} | {} | Age: {} | {} | Phone: {} | {}",
            self.patient_id, self.name, self.age, self.gender, self.phone, self.status
        );
    }
}

impl Validatable for Patient {
    fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("Patient name cannot be empty.".to_string());
        }
        if self.age > 120 {
            return Err(format!(
                "Invalid age {}. Age must be between 0 and 120.",
                self.age
            ));
        }
        if !is_valid_phone(&self.phone) {
            return Err("Phone number must contain exactly 10 digits.".to_string());
        }
        Ok(())
    }
}
