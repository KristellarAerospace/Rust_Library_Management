use crate::traits::{DisplayInfo, Validatable};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Gender { Male, Female, Other }
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PatientStatus { Active, Inactive }

#[derive(Debug, Clone)]
pub struct Patient {
    pub patient_id: u32,
    pub name: String,
    pub age: u8,
    pub phone: String,
    pub gender: Gender,
    pub status: PatientStatus,
}
impl Validatable for Patient {
    fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() { return Err("Patient name is required".into()); }
        if self.age == 0 { return Err("Age must be greater than zero".into()); }
        if self.phone.trim().is_empty() { return Err("Phone is required".into()); }
        Ok(())
    }
}
impl DisplayInfo for Patient {
    fn display_info(&self) {
        println!("Patient #{} | {} | age {} | {} | {:?} | {:?}", self.patient_id, self.name, self.age, self.phone, self.gender, self.status);
    }
}
