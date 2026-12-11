use hospital_management::errors::HospitalError;
use hospital_management::models::{Gender, Patient, PatientStatus};
use hospital_management::services::patient_service::PatientService;
use hospital_management::storage::HospitalStorage;
use hospital_management::traits::DisplayInfo;

#[test]
fn register_valid_patient_succeeds() {
    let mut storage = HospitalStorage::new();
    let patient = Patient::new(101, "Alice Johnson", 32, "+1-555-0101", Gender::Female);

    let registered = PatientService::register_patient(&mut storage, patient)
        .expect("valid patient should register");

    assert_eq!(registered.patient_id, 101);
    assert_eq!(registered.name, "Alice Johnson");
    assert_eq!(registered.age, 32);
    assert_eq!(registered.status, PatientStatus::Active);
    assert!(registered.display_info().contains("Alice Johnson"));
    assert_eq!(PatientService::get_all_patients(&storage).len(), 1);
}

#[test]
fn register_duplicate_patient_id_is_rejected() {
    let mut storage = HospitalStorage::new();
    PatientService::register_patient(
        &mut storage,
        Patient::new(101, "Alice Johnson", 32, "555-0101", Gender::Female),
    )
    .unwrap();

    let result = PatientService::register_patient(
        &mut storage,
        Patient::new(101, "Bob Smith", 45, "555-0102", Gender::Male),
    );

    assert_eq!(result, Err(HospitalError::DuplicatePatientId(101)));
    assert_eq!(PatientService::get_all_patients(&storage).len(), 1);
}

#[test]
fn search_existing_patient_by_id_and_name() {
    let mut storage = HospitalStorage::new();
    PatientService::register_patient(
        &mut storage,
        Patient::new(101, "Alice Johnson", 32, "555-0101", Gender::Female),
    )
    .unwrap();
    PatientService::register_patient(
        &mut storage,
        Patient::new(102, "Alan Carter", 29, "555-0102", Gender::Male),
    )
    .unwrap();

    let found = PatientService::find_patient_by_id(&storage, 102).expect("patient should exist");
    assert_eq!(found.name, "Alan Carter");

    let by_name = PatientService::search_patients_by_name(&storage, "al").unwrap();
    assert_eq!(by_name.len(), 2);
}

#[test]
fn search_missing_patient_returns_none() {
    let storage = HospitalStorage::new();
    assert!(PatientService::find_patient_by_id(&storage, 999).is_none());
}

#[test]
fn update_patient_validates_before_mutating_state() {
    let mut storage = HospitalStorage::new();
    PatientService::register_patient(
        &mut storage,
        Patient::new(101, "Alice Johnson", 32, "555-0101", Gender::Female),
    )
    .unwrap();

    // Invalid age must fail and leave existing state untouched.
    let err = PatientService::update_patient(
        &mut storage,
        101,
        "Alice Updated",
        0,
        "555-9999",
        Gender::Female,
    );
    assert!(matches!(err, Err(HospitalError::InvalidInput(_))));

    let untouched = PatientService::find_patient_by_id(&storage, 101).unwrap();
    assert_eq!(untouched.name, "Alice Johnson");
    assert_eq!(untouched.age, 32);

    // Valid update should succeed.
    PatientService::update_patient(
        &mut storage,
        101,
        "Alice Williams",
        33,
        "555-9999",
        Gender::Female,
    )
    .unwrap();
    let updated = PatientService::find_patient_by_id(&storage, 101).unwrap();
    assert_eq!(updated.name, "Alice Williams");
    assert_eq!(updated.age, 33);
}

#[test]
fn deactivate_patient_and_filter_active_inactive() {
    let mut storage = HospitalStorage::new();
    PatientService::register_patient(
        &mut storage,
        Patient::new(101, "Alice Johnson", 32, "555-0101", Gender::Female),
    )
    .unwrap();
    PatientService::register_patient(
        &mut storage,
        Patient::new(102, "Bob Smith", 45, "555-0102", Gender::Male),
    )
    .unwrap();

    PatientService::deactivate_patient(&mut storage, 102).unwrap();

    let active = PatientService::get_active_patients(&storage);
    let inactive = PatientService::get_inactive_patients(&storage);
    assert_eq!(active.len(), 1);
    assert_eq!(active[0].patient_id, 101);
    assert_eq!(inactive.len(), 1);
    assert_eq!(inactive[0].patient_id, 102);

    // Deactivating an already inactive patient returns PatientInactive.
    assert_eq!(
        PatientService::deactivate_patient(&mut storage, 102),
        Err(HospitalError::PatientInactive(102))
    );
}

#[test]
fn sort_patients_by_name_returns_alphabetical_order() {
    let mut storage = HospitalStorage::new();
    PatientService::register_patient(
        &mut storage,
        Patient::new(1, "Zoe Adams", 25, "555-1111", Gender::Female),
    )
    .unwrap();
    PatientService::register_patient(
        &mut storage,
        Patient::new(2, "adam Baker", 40, "555-2222", Gender::Male),
    )
    .unwrap();

    let sorted = PatientService::get_patients_sorted_by_name(&storage);
    assert_eq!(sorted[0].name, "adam Baker");
    assert_eq!(sorted[1].name, "Zoe Adams");
}
