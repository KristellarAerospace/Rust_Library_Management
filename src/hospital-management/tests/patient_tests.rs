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

use crate::models::patient::{Patient, Gender, PatientStatus};
use crate::storage::Hospital;
use crate::errors::HospitalError;

fn patient() -> Patient {
    Patient {
        patient_id: 1,
        name: String::from("Amit"),
        age: 24,
        phone: String::from("9876543210"),
        gender: Gender::Male,
        status: PatientStatus::Active,
    }
}

#[test]
fn register_valid_patient() {
    let mut hospital = Hospital::new();
    assert!(hospital.register_patient(patient()).is_ok());
}

#[test]
fn duplicate_patient() {
    let mut hospital = Hospital::new();
    hospital.register_patient(patient()).unwrap();
    assert_eq!(hospital.register_patient(patient()), Err(HospitalError::DuplicateId));
}

#[test]
fn search_existing_patient() {
    let mut hospital = Hospital::new();
    hospital.register_patient(patient()).unwrap();
    assert_eq!(hospital.search_patient(1).unwrap().name, "Amit");
}

#[test]
fn search_missing_patient() {
    let hospital = Hospital::new();
    assert!(hospital.search_patient(99).is_none());
}
