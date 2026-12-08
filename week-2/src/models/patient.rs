//! The patient record and the two enums that only make sense on a patient.

use std::str::FromStr;

use crate::errors::HospitalError;
use crate::traits::{DisplayInfo, Validatable};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gender {
    Male,
    Female,
    Other,
}

/// Lets the menu do `read(..).parse::<Gender>()`. I accept the full word or
/// its first letter, in any case, because that's what staff actually type.
impl FromStr for Gender {
    type Err = HospitalError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "m" | "male" => Ok(Self::Male),
            "f" | "female" => Ok(Self::Female),
            "o" | "other" => Ok(Self::Other),
            _ => Err(HospitalError::Invalid(format!(
                "'{s}' is not a gender (use M, F or O)"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PatientStatus {
    Active,
    Inactive,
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
    /// Builds an `Active` patient with trimmed text fields. I don't validate
    /// here. `register_patient` and `update_patient` do that, so a bad record
    /// can be built but can never get into storage.
    pub fn new(patient_id: u32, name: &str, age: u8, phone: &str, gender: Gender) -> Self {
        Self {
            patient_id,
            name: name.trim().into(),
            age,
            phone: phone.trim().into(),
            gender,
            status: PatientStatus::Active,
        }
    }
}

impl Validatable for Patient {
    fn validate(&self) -> Result<(), String> {
        // I reserve 0 so a stray empty/default value can never pass as a real ID.
        if self.patient_id == 0 {
            return Err("patient ID must be a positive number".into());
        }
        if self.name.is_empty() {
            return Err("patient name cannot be empty".into());
        }
        // `u8` already stops negatives and anything over 255; I cap it lower to catch typos like 250.
        if self.age > 130 {
            return Err(format!("age {} is not realistic", self.age));
        }
        // 7..=15 digits covers local numbers up to full E.164 numbers without the '+'.
        if !(7..=15).contains(&self.phone.len()) || !self.phone.bytes().all(|b| b.is_ascii_digit())
        {
            return Err(format!("phone '{}' must be 7 to 15 digits", self.phone));
        }
        Ok(())
    }
}

impl Patient {
    /// Column titles for `display_info` rows. I keep them right next to the row
    /// format so the two can't drift apart.
    pub const HEADER: &str = "ID    Name                 Age  Phone            Gender  Status";
}

impl DisplayInfo for Patient {
    fn display_info(&self) {
        // Derived `Debug` ignores width flags, so I format the enum into a String first to pad it.
        let gender = format!("{:?}", self.gender);
        println!(
            "{:<5} {:<20} {:>3}  {:<16} {gender:<7} {:?}",
            self.patient_id, self.name, self.age, self.phone, self.status
        );
    }
}
