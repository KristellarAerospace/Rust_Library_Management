//! Integration tests for patient registration, search and status changes.

use hospital_management::errors::HospitalError;
use hospital_management::models::{Gender, Patient, PatientStatus};
use hospital_management::storage::Storage;

fn alice() -> Patient {
    Patient::new(1, "Alice", 30, "9876543210", Gender::Female)
}

#[test]
fn register_valid_patient() {
    let mut h = Storage::default();
    assert_eq!(h.register_patient(alice()), Ok(()));
    assert_eq!(h.patients().len(), 1);
}

#[test]
fn register_duplicate_patient_id_fails() {
    let mut h = Storage::default();
    h.register_patient(alice()).unwrap();
    let twin = Patient::new(1, "Bob", 40, "9123456780", Gender::Male);
    assert_eq!(h.register_patient(twin), Err(HospitalError::DuplicateId(1)));
}

#[test]
fn register_invalid_patient_fails() {
    let mut h = Storage::default();
    let blank = Patient::new(2, "  ", 30, "9876543210", Gender::Other);
    let bad_phone = Patient::new(3, "Carl", 30, "12ab", Gender::Male);
    assert!(matches!(
        h.register_patient(blank),
        Err(HospitalError::Invalid(_))
    ));
    assert!(matches!(
        h.register_patient(bad_phone),
        Err(HospitalError::Invalid(_))
    ));
    assert!(h.patients().is_empty());
}

#[test]
fn search_existing_patient_by_id_and_name() {
    let mut h = Storage::default();
    h.register_patient(alice()).unwrap();
    assert_eq!(h.patient(1).map(|p| p.name.as_str()), Some("Alice"));
    assert_eq!(h.search_patients_by_name("ALI").len(), 1);
}

#[test]
fn search_unknown_patient_id_returns_none() {
    let h = Storage::default();
    assert!(h.patient(99).is_none());
}

#[test]
fn update_keeps_status_and_deactivate_filters() {
    let mut h = Storage::default();
    h.register_patient(alice()).unwrap();
    h.deactivate_patient(1).unwrap();
    h.update_patient(Patient::new(
        1,
        "Alice Smith",
        31,
        "9876543210",
        Gender::Female,
    ))
    .unwrap();
    let p = h.patient(1).unwrap();
    assert_eq!(
        (p.name.as_str(), p.status),
        ("Alice Smith", PatientStatus::Inactive)
    );
    assert!(h.patients_by_status(PatientStatus::Active).is_empty());
    assert_eq!(h.deactivate_patient(7), Err(HospitalError::PatientNotFound));
}
