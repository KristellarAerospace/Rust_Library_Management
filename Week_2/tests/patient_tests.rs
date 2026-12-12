
use week_2::errors::HospitalError;
use week_2::models::patient::{Gender, Patient, PatientStatus};
use week_2::services::patient_service::PatientService;

fn sample_patient(id: u32) -> Patient {
    Patient {
        patient_id: id,
        name: "Rahul Sharma".to_string(),
        age: 25,
        phone: "9876543210".to_string(),
        gender: Gender::Male,
        status: PatientStatus::Active,
    }
}

#[test]
fn test_add_patient() {
    let mut service = PatientService::new();

    assert_eq!(service.add_patient(sample_patient(101)), Ok(()));
    assert_eq!(service.all_patients().len(), 1);
}

#[test]
fn test_duplicate_patient_id() {
    let mut service = PatientService::new();

    service.add_patient(sample_patient(101)).unwrap();

    assert_eq!(
        service.add_patient(sample_patient(101)),
        Err(HospitalError::DuplicatePatientId)
    );
}

#[test]
fn test_invalid_patient() {
    let mut service = PatientService::new();

    let mut patient = sample_patient(101);
    patient.phone = "12345".to_string();

    assert_eq!(
        service.add_patient(patient),
        Err(HospitalError::InvalidPatient)
    );
}

#[test]
fn test_deactivate_patient() {
    let mut service = PatientService::new();

    service.add_patient(sample_patient(101)).unwrap();

    assert_eq!(service.deactivate_patient(101), Ok(()));

    assert_eq!(
        service.find_patient_by_id(101).unwrap().status,
        PatientStatus::Inactive
    );
}

#[test]
fn test_patient_not_found() {
    let mut service = PatientService::new();

    assert_eq!(
        service.deactivate_patient(999),
        Err(HospitalError::PatientNotFound)
    );
}


#[test]
fn test_search_existing_patient() {
    let mut service = PatientService::new();

    let patient = Patient {
        patient_id: 501,
        name: "Ananya Roy".to_string(),
        age: 28,
        phone: "9876543210".to_string(),
        gender: Gender::Female,
        status: PatientStatus::Active,
    };

    service.add_patient(patient).unwrap();

    let result = service.find_patient_by_id(501);

    assert!(result.is_some());
    assert_eq!(result.unwrap().name, "Ananya Roy");
}

#[test]
fn test_search_missing_patient() {
    let service = PatientService::new();

    let result = service.find_patient_by_id(999);

    assert!(result.is_none());
}
