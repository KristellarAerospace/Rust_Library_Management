
use week2::errors::HospitalError;
use week2::models::{Gender, Patient, PatientStatus};
use week2::services::PatientService;
use week2::storage::HospitalStorage;

fn create_test_patient(id: u32, name: &str) -> Patient {
    Patient {
        patient_id: id,
        name: name.to_string(),
        age: 25,
        phone: "9876543210".to_string(),
        gender: Gender::Female,
        status: PatientStatus::Active,
    }
}

#[test]
fn test_register_valid_patient() {
    let mut storage = HospitalStorage::default();
    let patient = create_test_patient(1, "Ananya");

    let result = PatientService::register_patient(
        &mut storage,
        patient,
    );

    assert!(result.is_ok());
    assert_eq!(storage.patients.len(), 1);
}

#[test]
fn test_register_duplicate_patient_id() {
    let mut storage = HospitalStorage::default();

    let patient1 = create_test_patient(1, "Ananya");
    let patient2 = create_test_patient(1, "Riya");

    PatientService::register_patient(&mut storage, patient1)
        .unwrap();

    let result = PatientService::register_patient(
        &mut storage,
        patient2,
    );

    assert_eq!(
        result,
        Err(HospitalError::DuplicatePatientId)
    );
}

#[test]
fn test_search_existing_patient() {
    let mut storage = HospitalStorage::default();

    let patient = create_test_patient(1, "Ananya");

    PatientService::register_patient(&mut storage, patient)
        .unwrap();

    let result =
        PatientService::search_patient_by_id(&storage, 1);

    assert!(result.is_some());
    assert_eq!(result.unwrap().name, "Ananya");
}

#[test]
fn test_search_nonexistent_patient() {
    let storage = HospitalStorage::default();

    let result =
        PatientService::search_patient_by_id(&storage, 999);

    assert!(result.is_none());
}

#[test]
fn test_search_patient_by_name() {
    let mut storage = HospitalStorage::default();

    PatientService::register_patient(
        &mut storage,
        create_test_patient(1, "Ananya Goswami"),
    )
    .unwrap();

    PatientService::register_patient(
        &mut storage,
        create_test_patient(2, "Riya Sharma"),
    )
    .unwrap();

    let results =
        PatientService::search_patient_by_name(
            &storage,
            "ananya",
        );

    assert_eq!(results.len(), 1);
    assert_eq!(results[0].patient_id, 1);
}

#[test]
fn test_update_patient_details() {
    let mut storage = HospitalStorage::default();

    PatientService::register_patient(
        &mut storage,
        create_test_patient(1, "Ananya"),
    )
    .unwrap();

    let result = PatientService::update_patient(
        &mut storage,
        1,
        "Ananya Sharma".to_string(),
        26,
        "9123456789".to_string(),
        Gender::Female,
    );

    assert!(result.is_ok());

    let updated =
        PatientService::search_patient_by_id(&storage, 1)
            .unwrap();

    assert_eq!(updated.name, "Ananya Sharma");
    assert_eq!(updated.age, 26);
    assert_eq!(updated.phone, "9123456789");
}

#[test]
fn test_deactivate_patient() {
    let mut storage = HospitalStorage::default();

    PatientService::register_patient(
        &mut storage,
        create_test_patient(1, "Ananya"),
    )
    .unwrap();

    let result =
        PatientService::deactivate_patient(&mut storage, 1);

    assert!(result.is_ok());

    let patient =
        PatientService::search_patient_by_id(&storage, 1)
            .unwrap();

    assert_eq!(patient.status, PatientStatus::Inactive);
}

#[test]
fn test_update_nonexistent_patient() {
    let mut storage = HospitalStorage::default();

    let result = PatientService::update_patient(
        &mut storage,
        999,
        "Unknown".to_string(),
        25,
        "9876543210".to_string(),
        Gender::Other,
    );

    assert_eq!(
        result,
        Err(HospitalError::PatientNotFound)
    );
}
