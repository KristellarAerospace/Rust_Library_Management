#[path = "../src/models/mod.rs"]
mod models;

#[path = "../src/services/mod.rs"]
mod services;

#[path = "../src/traits.rs"]
mod traits;

#[path = "../src/errors.rs"]
mod errors;

#[path = "../src/storage.rs"]
mod storage;

use crate::models::doctor::Doctor;
use crate::storage::Hospital;
use crate::errors::HospitalError;

fn doctor() -> Doctor {
    Doctor {
        doctor_id: 1,
        name: String::from("Dr. Roy"),
        specialization: String::from("Cardiology"),
        consultation_fee: 500.0,
        availability: true,
    }
}

#[test]
fn add_valid_doctor() {
    let mut hospital = Hospital::new();
    assert!(hospital.add_doctor(doctor()).is_ok());
}

#[test]
fn duplicate_doctor() {
    let mut hospital = Hospital::new();
    hospital.add_doctor(doctor()).unwrap();
    assert_eq!(hospital.add_doctor(doctor()), Err(HospitalError::DuplicateId));
}
