#[derive(Debug, Clone, PartialEq)]
pub enum Gender {
    Male,
    Female,
    Other,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PatientStatus {
    Active,
    Inactive,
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