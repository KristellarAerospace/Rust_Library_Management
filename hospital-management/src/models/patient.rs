use crate::{errors::HospitalError, traits::{DisplayInfo, Validatable}};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Gender { Male, Female, Other }

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PatientStatus { Active, Inactive }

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
    pub fn new(patient_id: u32, name: impl Into<String>, age: u8, phone: impl Into<String>, gender: Gender) -> Self {
        Self { patient_id, name: name.into(), age, phone: phone.into(), gender, status: PatientStatus::Active }
    }
}

impl DisplayInfo for Patient {
    fn display_info(&self) {
        println!("Patient #{} | {} | Age: {} | Phone: {} | {:?} | {:?}", self.patient_id, self.name, self.age, self.phone, self.gender, self.status);
    }
}

impl Validatable for Patient {
    fn validate(&self) -> Result<(), HospitalError> {
        if self.patient_id == 0 { return Err(HospitalError::InvalidInput("patient ID must be greater than zero".into())); }
        if self.name.trim().is_empty() { return Err(HospitalError::InvalidInput("patient name cannot be empty".into())); }
        if self.age == 0 { return Err(HospitalError::InvalidInput("patient age must be greater than zero".into())); }
        if self.phone.trim().is_empty() { return Err(HospitalError::InvalidInput("phone cannot be empty".into())); }
        Ok(())
    }
}
