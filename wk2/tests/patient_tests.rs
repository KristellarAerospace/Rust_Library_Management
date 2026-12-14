mod common;

use common::{hospital, patient};
use hospital_management::errors::HospitalError;
use hospital_management::models::PatientStatus;
use hospital_management::services::PatientService;

#[test]
fn registers_a_valid_patient() {
    let mut patients = PatientService::new();
    assert_eq!(patients.register(patient(1, "Asha Rao")), Ok(()));
    assert_eq!(patients.all().len(), 1);
}

#[test]
fn rejects_a_duplicate_patient_id() {
    let (mut patients, _, _) = hospital();
    assert_eq!(
        patients.register(patient(1, "Someone Else")),
        Err(HospitalError::DuplicatePatientId(1))
    );
    assert_eq!(patients.find(1).unwrap().name, "Asha Rao");
}

#[test]
fn finds_an_existing_patient_by_id_and_name() {
    let (patients, _, _) = hospital();
    assert_eq!(patients.find(2).unwrap().name, "Vikram Shah");
    assert_eq!(patients.search_by_name("ASHA")[0].patient_id, 1);
}

#[test]
fn returns_none_for_an_unknown_patient_id() {
    let (patients, _, _) = hospital();
    assert!(patients.find(99).is_none());
}

#[test]
fn rejects_invalid_patient_details() {
    let mut patients = PatientService::new();
    let mut bad_phone = patient(1, "Asha");
    bad_phone.phone = "12ab".to_string();
    for invalid in [patient(1, "   "), bad_phone] {
        assert!(matches!(
            patients.register(invalid),
            Err(HospitalError::Validation(_))
        ));
    }
    assert!(patients.all().is_empty());
}

#[test]
fn failed_update_leaves_the_patient_unchanged() {
    let (mut patients, _, _) = hospital();
    assert!(patients.update(patient(1, "")).is_err());
    assert_eq!(patients.find(1).unwrap().name, "Asha Rao");
}

#[test]
fn deactivation_moves_a_patient_to_the_inactive_list() {
    let (mut patients, _, _) = hospital();
    patients.set_status(1, PatientStatus::Inactive).unwrap();
    // An update must not silently reactivate the patient.
    patients.update(patient(1, "Asha R.")).unwrap();
    assert_eq!(patients.by_status(PatientStatus::Inactive)[0].patient_id, 1);
    assert_eq!(patients.by_status(PatientStatus::Active)[0].patient_id, 2);
}
