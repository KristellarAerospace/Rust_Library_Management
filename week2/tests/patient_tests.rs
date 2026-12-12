use week2::models::patient::{Gender, Patient};

use week2::services::patient_service::{
    find_patient_by_id,
    register_patient_record,
};

fn create_patient(id: u32, name: &str) -> Patient {
    Patient::new(
        id,
        name.to_string(),
        25,
        "9876543210".to_string(),
        Gender::Male,
    )
}

#[test]
fn test_register_valid_patient() {
    let mut patients = Vec::new();

    let patient = create_patient(1, "Rahul");

    let result = register_patient_record(&mut patients, patient);

    assert!(result.is_ok());
    assert_eq!(patients.len(), 1);
}

#[test]
fn test_register_duplicate_patient_id() {
    let mut patients = Vec::new();

    let patient1 = create_patient(1, "Rahul");
    let patient2 = create_patient(1, "Amit");

    register_patient_record(&mut patients, patient1).unwrap();

    let result = register_patient_record(&mut patients, patient2);

    assert!(result.is_err());
    assert_eq!(patients.len(), 1);
}

#[test]
fn test_search_existing_patient() {
    let mut patients = Vec::new();

    let patient = create_patient(1, "Rahul");

    register_patient_record(&mut patients, patient).unwrap();

    let result = find_patient_by_id(&patients, 1);

    assert!(result.is_some());
    assert_eq!(result.unwrap().name, "Rahul");
}

#[test]
fn test_search_invalid_patient_id() {
    let patients: Vec<Patient> = Vec::new();

    let result = find_patient_by_id(&patients, 999);

    assert!(result.is_none());
}