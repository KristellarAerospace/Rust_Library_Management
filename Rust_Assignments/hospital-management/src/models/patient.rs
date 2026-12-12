use crate::traits::{DisplayInfo, Validatable};

#[derive(Debug, PartialEq)]
pub enum Gender {
    Male,
    Female,
    Other,
}

#[derive(Debug, PartialEq)]
pub enum PatientStatus {
    Active,
    Inactive,
}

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
        println!("ID: {} | Name: {} | Age: {} | Phone: {} | Gender: {:?} | Status: {:?}",
            self.patient_id, self.name, self.age, self.phone, self.gender, self.status);
    }
}

impl Validatable for Patient {
    fn validate(&self) -> Result<(), String> {
        if self.patient_id == 0 || self.name.trim().is_empty() || self.age > 120 {
            return Err(String::from("Enter a valid ID, name and age (0-120)"));
        }
        if self.phone.len() != 10 || !self.phone.chars().all(|c| c.is_ascii_digit()) {
            return Err(String::from("Phone must contain 10 digits"));
        }
        Ok(())
    }
}
