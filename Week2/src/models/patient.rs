
use crate::traits::{DisplayInfo, Validatable};


// Enum representing patient gender
#[derive(Debug, Clone, PartialEq)]
pub enum Gender {
    Male,
    Female,
    Other,
}


// Enum representing patient account status
#[derive(Debug, Clone, PartialEq)]
pub enum PatientStatus {
    Active,
    Inactive,
}


// Patient structure
#[derive(Debug, Clone)]
pub struct Patient {
    pub patient_id: u32,
    pub name: String,
    pub age: u8,
    pub phone: String,
    pub gender: Gender,
    pub status: PatientStatus,
}


// Implementation of DisplayInfo trait
impl DisplayInfo for Patient {
    fn display_info(&self) {
        println!("-----------------------------------");
        println!("          PATIENT DETAILS          ");
        println!("-----------------------------------");

        println!("Patient ID : {}", self.patient_id);
        println!("Name       : {}", self.name);
        println!("Age        : {}", self.age);
        println!("Phone      : {}", self.phone);
        println!("Gender     : {:?}", self.gender);
        println!("Status     : {:?}", self.status);

        println!("-----------------------------------");
    }
}


// Implementation of Validatable trait
impl Validatable for Patient {
    fn validate(&self) -> Result<(), String> {

        // Validate patient ID
        if self.patient_id == 0 {
            return Err("Patient ID cannot be zero.".to_string());
        }

        // Validate patient name
        if self.name.trim().is_empty() {
            return Err("Patient name cannot be empty.".to_string());
        }

        // Validate patient age
        if self.age == 0 || self.age > 120 {
            return Err("Patient age must be between 1 and 120.".to_string());
        }

        // Validate phone number
        let phone = self.phone.trim();

        if phone.is_empty() {
            return Err("Phone number cannot be empty.".to_string());
        }

        if !phone.chars().all(|c| c.is_ascii_digit()) {
            return Err("Phone number must contain only digits.".to_string());
        }

        if phone.len() < 10 || phone.len() > 15 {
            return Err(
                "Phone number must contain between 10 and 15 digits.".to_string()
            );
        }

        Ok(())
    }
}
