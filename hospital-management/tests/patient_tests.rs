use hospital_management::errors::HospitalError;
use hospital_management::models::{Gender, Patient, PatientStatus};
use hospital_management::services::PatientService;
use hospital_management::storage::HospitalStorage;

fn sample_patient(id: u32, name: &str) -> Patient {
    Patient::new(id, name.to_string(), 30, "9876543210".to_string(), Gender::Male)
}

#[test]
fn register_valid_patient_succeeds() {
    let mut storage = HospitalStorage::new();
    let result = PatientService::register_patient(&mut storage, sample_patient(1, "Aarav Sharma"));
    assert!(result.is_ok());
    assert_eq!(PatientService::get_all_patients(&storage).len(), 1);
}

#[test]
fn register_duplicate_patient_id_returns_error() {
    let mut storage = HospitalStorage::new();
    PatientService::register_patient(&mut storage, sample_patient(1, "Aarav Sharma")).unwrap();
    let result = PatientService::register_patient(&mut storage, sample_patient(1, "Duplicate User"));
    assert!(matches!(result, Err(HospitalError::DuplicateId(_))));
}

#[test]
fn search_existing_patient_by_id_returns_patient() {
    let mut storage = HospitalStorage::new();
    PatientService::register_patient(&mut storage, sample_patient(10, "Meera Nair")).unwrap();
    let found = PatientService::find_patient_by_id(&storage, 10);
    assert!(found.is_some());
    assert_eq!(found.unwrap().name, "Meera Nair");
}

#[test]
fn search_invalid_patient_id_returns_none() {
    let storage = HospitalStorage::new();
    assert!(PatientService::find_patient_by_id(&storage, 999).is_none());
}

#[test]
fn search_update_deactivate_and_filter_active_patients() {
    let mut storage = HospitalStorage::new();
    PatientService::register_patient(&mut storage, sample_patient(1, "Zoya Khan")).unwrap();
    PatientService::register_patient(&mut storage, sample_patient(2, "Aarav Patel")).unwrap();

    let by_name = PatientService::search_patients_by_name(&storage, "zoya");
    assert_eq!(by_name.len(), 1);
    assert_eq!(by_name[0].patient_id, 1);

    PatientService::update_patient(
        &mut storage,
        1,
        Some("Zoya Ali".to_string()),
        Some(31),
        None,
        Some(Gender::Female),
    )
    .unwrap();
    assert_eq!(PatientService::find_patient_by_id(&storage, 1).unwrap().name, "Zoya Ali");

    PatientService::deactivate_patient(&mut storage, 1).unwrap();
    assert_eq!(
        PatientService::find_patient_by_id(&storage, 1).unwrap().status,
        PatientStatus::Inactive
    );

    let active = PatientService::find_active_patients(&storage);
    let inactive = PatientService::find_inactive_patients(&storage);
    assert_eq!(active.len(), 1);
    assert_eq!(active[0].patient_id, 2);
    assert_eq!(inactive.len(), 1);
    assert_eq!(inactive[0].patient_id, 1);

    let sorted = PatientService::list_patients_sorted_by_name(&storage);
    assert_eq!(sorted[0].name, "Aarav Patel");
    assert_eq!(sorted[1].name, "Zoya Ali");
}
