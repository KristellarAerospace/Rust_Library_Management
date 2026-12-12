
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

impl Patient {
    pub fn new(
        patient_id: u32,
        name: String,
        age: u8,
        phone: String,
        gender: Gender,
    ) -> Self {
        Patient {
            patient_id,
            name,
            age,
            phone,
            gender,
            status: PatientStatus::Active,
        }
    }

    pub fn display(&self) {
        println!("Patient ID : {}", self.patient_id);
        println!("Name       : {}", self.name);
        println!("Age        : {}", self.age);
        println!("Phone      : {}", self.phone);
        println!("Gender     : {:?}", self.gender);
        println!("Status     : {:?}", self.status);
    }
}
