use hospital_management::errors::HospitalError;
use hospital_management::models::{Gender, Patient, PatientStatus};
use hospital_management::services::{PatientService, PatientUpdate};

fn sample_patient(id: u32, name: &str) -> Patient {
    Patient::new(id, name, 30, "9876543210", Gender::Female)
}

#[test]
fn register_valid_patient_succeeds() {
    let mut service = PatientService::new();
    let result = service.register(sample_patient(1, "Asha Roy"));
    assert!(result.is_ok());
    assert_eq!(service.all().len(), 1);
}

#[test]
fn register_duplicate_patient_id_fails() {
    let mut service = PatientService::new();
    service.register(sample_patient(1, "Asha Roy")).unwrap();
    let result = service.register(sample_patient(1, "Someone Else"));
    assert_eq!(result, Err(HospitalError::DuplicatePatientId(1)));
    assert_eq!(service.all().len(), 1);
}

#[test]
fn register_patient_with_empty_name_fails() {
    let mut service = PatientService::new();
    let result = service.register(sample_patient(1, "   "));
    assert!(matches!(result, Err(HospitalError::ValidationError(_))));
}

#[test]
fn register_patient_with_bad_phone_fails() {
    let mut service = PatientService::new();
    let patient = Patient::new(1, "Asha Roy", 30, "12345", Gender::Female);
    assert!(matches!(
        service.register(patient),
        Err(HospitalError::ValidationError(_))
    ));
}

#[test]
fn search_existing_patient_returns_patient() {
    let mut service = PatientService::new();
    service.register(sample_patient(7, "Rahul Das")).unwrap();
    let found = service.find(7);
    assert!(found.is_some());
    assert_eq!(found.unwrap().name, "Rahul Das");
}

#[test]
fn search_invalid_patient_id_returns_none() {
    let service = PatientService::new();
    assert!(service.find(999).is_none());
}

#[test]
fn search_patients_by_name_is_case_insensitive() {
    let mut service = PatientService::new();
    service.register(sample_patient(1, "Asha Roy")).unwrap();
    service.register(sample_patient(2, "Rahul Das")).unwrap();
    assert_eq!(service.search_by_name("ROY").len(), 1);
    assert_eq!(service.search_by_name("zzz").len(), 0);
}

#[test]
fn update_patient_changes_only_given_fields() {
    let mut service = PatientService::new();
    service.register(sample_patient(1, "Asha Roy")).unwrap();
    let changes = PatientUpdate {
        phone: Some("9000000000".to_string()),
        ..Default::default()
    };
    service.update(1, changes).unwrap();
    let patient = service.find(1).unwrap();
    assert_eq!(patient.phone, "9000000000");
    assert_eq!(patient.name, "Asha Roy");
}

#[test]
fn update_patient_with_invalid_data_keeps_old_record() {
    let mut service = PatientService::new();
    service.register(sample_patient(1, "Asha Roy")).unwrap();
    let changes = PatientUpdate {
        name: Some("".to_string()),
        ..Default::default()
    };
    assert!(service.update(1, changes).is_err());
    assert_eq!(service.find(1).unwrap().name, "Asha Roy");
}

#[test]
fn deactivate_patient_moves_patient_to_inactive_list() {
    let mut service = PatientService::new();
    service.register(sample_patient(1, "Asha Roy")).unwrap();
    service.register(sample_patient(2, "Rahul Das")).unwrap();
    service.deactivate(2).unwrap();
    assert_eq!(service.with_status(PatientStatus::Active).len(), 1);
    assert_eq!(service.with_status(PatientStatus::Inactive).len(), 1);
    assert_eq!(
        service.deactivate(2),
        Err(HospitalError::PatientAlreadyInactive(2))
    );
}
