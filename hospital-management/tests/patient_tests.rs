use hospital_management::errors::HospitalError;
use hospital_management::models::{Gender, Patient, PatientStatus};
use hospital_management::services::patient_service;
use hospital_management::storage::HospitalStorage;

#[test]
fn register_valid_patient_succeeds() {
    let mut storage = HospitalStorage::new();
    let patient = Patient::new(
        1,
        String::from("Alice Johnson"),
        29,
        String::from("555-0101"),
        Gender::Female,
    );

    let result = patient_service::register_patient(&mut storage, patient);
    assert!(result.is_ok());
    assert_eq!(patient_service::get_all_patients(&storage).len(), 1);
}

#[test]
fn register_duplicate_patient_id_returns_error() {
    let mut storage = HospitalStorage::new();
    let p1 = Patient::new(
        1,
        String::from("Alice Johnson"),
        29,
        String::from("555-0101"),
        Gender::Female,
    );
    let p2 = Patient::new(
        1,
        String::from("Bob Smith"),
        41,
        String::from("555-0202"),
        Gender::Male,
    );

    assert!(patient_service::register_patient(&mut storage, p1).is_ok());
    let err = patient_service::register_patient(&mut storage, p2).unwrap_err();
    assert!(matches!(err, HospitalError::DuplicateId(_)));
}

#[test]
fn search_existing_patient_returns_patient() {
    let mut storage = HospitalStorage::new();
    let patient = Patient::new(
        10,
        String::from("Charlie Brown"),
        35,
        String::from("555-0303"),
        Gender::Male,
    );
    patient_service::register_patient(&mut storage, patient).unwrap();

    let found = patient_service::search_patient_by_id(&storage, 10);
    assert!(found.is_some());
    assert_eq!(found.unwrap().name, "Charlie Brown");
}

#[test]
fn search_invalid_patient_id_returns_none() {
    let storage = HospitalStorage::new();
    assert!(patient_service::search_patient_by_id(&storage, 999).is_none());
}

#[test]
fn update_deactivate_and_filter_patients() {
    let mut storage = HospitalStorage::new();
    patient_service::register_patient(
        &mut storage,
        Patient::new(
            1,
            String::from("Zara"),
            24,
            String::from("555-1111"),
            Gender::Female,
        ),
    )
    .unwrap();
    patient_service::register_patient(
        &mut storage,
        Patient::new(
            2,
            String::from("Aaron"),
            52,
            String::from("555-2222"),
            Gender::Other,
        ),
    )
    .unwrap();

    patient_service::update_patient(
        &mut storage,
        1,
        String::from("Zara Khan"),
        25,
        String::from("555-9999"),
        Gender::Female,
    )
    .unwrap();
    patient_service::deactivate_patient(&mut storage, 2).unwrap();

    let updated = patient_service::search_patient_by_id(&storage, 1).unwrap();
    assert_eq!(updated.name, "Zara Khan");
    assert_eq!(updated.age, 25);

    let active = patient_service::find_active_patients(&storage);
    let inactive = patient_service::find_inactive_patients(&storage);
    assert_eq!(active.len(), 1);
    assert_eq!(inactive.len(), 1);
    assert_eq!(inactive[0].status, PatientStatus::Inactive);

    let by_name = patient_service::search_patients_by_name(&storage, "khan");
    assert_eq!(by_name.len(), 1);
    assert_eq!(by_name[0].patient_id, 1);

    let sorted = patient_service::get_patients_sorted_by_name(&storage);
    assert_eq!(sorted[0].name, "Aaron");
    assert_eq!(sorted[1].name, "Zara Khan");
}

#[test]
fn register_invalid_patient_fails_validation() {
    let mut storage = HospitalStorage::new();
    let bad_patient = Patient::new(3, String::from("   "), 0, String::from(""), Gender::Male);
    let err = patient_service::register_patient(&mut storage, bad_patient).unwrap_err();
    assert!(matches!(err, HospitalError::ValidationError(_)));
}
