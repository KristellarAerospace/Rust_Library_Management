use crate::traits::{DisplayInfo, Validatable};
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Patient {
    pub patient_id: u32,
    pub name: String,
    pub age: u8,
    pub phone: String,
    pub gender: Gender,
    pub status: PatientStatus,
}

impl Patient {
    pub fn new(patient_id: u32, name: String, age: u8, phone: String, gender: Gender) -> Self {
        Self {
            patient_id,
            name,
            age,
            phone,
            gender,
            status: PatientStatus::Active,
        }
    }

    pub fn deactivate(&mut self) {
        self.status = PatientStatus::Inactive;
    }

    pub fn activate(&mut self) {
        self.status = PatientStatus::Active;
    }

    pub fn is_active(&self) -> bool {
        self.status == PatientStatus::Active
    }

    pub fn update_details(&mut self, name: Option<String>, age: Option<u8>, phone: Option<String>, gender: Option<Gender>) {
        if let Some(name) = name {
            self.name = name;
        }
        if let Some(age) = age {
            self.age = age;
        }
        if let Some(phone) = phone {
            self.phone = phone;
        }
        if let Some(gender) = gender {
            self.gender = gender;
        }
    }
}

impl DisplayInfo for Patient {
    fn display_info(&self) {
        println!(
            "Patient ID: {} | Name: {} | Age: {} | Phone: {} | Gender: {} | Status: {}",
            self.patient_id, self.name, self.age, self.phone, self.gender, self.status
        );
    }
}

impl Validatable for Patient {
    fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err("Patient name cannot be empty".to_string());
        }
        if self.age == 0 || self.age > 150 {
            return Err("Patient age must be between 1 and 150".to_string());
        }
        if self.phone.trim().is_empty() {
            return Err("Patient phone cannot be empty".to_string());
        }
        if self.phone.len() < 10 {
            return Err("Phone number must be at least 10 digits".to_string());
        }
        Ok(())
    }
}