use hospital_management::models::patient::{Gender, Patient, PatientStatus};
use hospital_management::services::PatientService;
use hospital_management::traits::{Validatable, DisplayInfo};
use std::fs;

fn clear_storage() {
    let _ = fs::remove_file("data/patients.json");
    let _ = fs::remove_file("data/doctors.json");
    let _ = fs::remove_file("data/appointments.json");
}

fn create_test_service() -> PatientService {
    clear_storage();
    PatientService::new()
}

#[test]
fn test_register_valid_patient() {
    let mut service = create_test_service();
    let result = service.register_patient(1, "John Doe".to_string(), 30, "1234567890".to_string(), Gender::Male);
    assert!(result.is_ok());
    assert_eq!(result.unwrap().patient_id, 1);
}

#[test]
fn test_register_duplicate_patient_id() {
    let mut service = create_test_service();
    service.register_patient(1, "John Doe".to_string(), 30, "1234567890".to_string(), Gender::Male).unwrap();
    let result = service.register_patient(1, "Jane Doe".to_string(), 25, "0987654321".to_string(), Gender::Female);
    assert!(result.is_err());
}

#[test]
fn test_search_existing_patient() {
    let mut service = create_test_service();
    service.register_patient(1, "John Doe".to_string(), 30, "1234567890".to_string(), Gender::Male).unwrap();
    let patient = service.find_patient_by_id(1);
    assert!(patient.is_some());
    assert_eq!(patient.unwrap().name, "John Doe");
}

#[test]
fn test_search_invalid_patient_id() {
    let service = create_test_service();
    let patient = service.find_patient_by_id(999);
    assert!(patient.is_none());
}

#[test]
fn test_search_patient_by_name() {
    let mut service = create_test_service();
    service.register_patient(1, "John Doe".to_string(), 30, "1234567890".to_string(), Gender::Male).unwrap();
    service.register_patient(2, "Jane Smith".to_string(), 25, "0987654321".to_string(), Gender::Female).unwrap();
    
    let results = service.search_patients_by_name("John");
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].name, "John Doe");
}

#[test]
fn test_update_patient() {
    let mut service = create_test_service();
    service.register_patient(1, "John Doe".to_string(), 30, "1234567890".to_string(), Gender::Male).unwrap();
    
    let result = service.update_patient(1, Some("John Smith".to_string()), Some(31), None, None);
    assert!(result.is_ok());
    let patient = result.unwrap();
    assert_eq!(patient.name, "John Smith");
    assert_eq!(patient.age, 31);
}

#[test]
fn test_deactivate_patient() {
    let mut service = create_test_service();
    service.register_patient(1, "John Doe".to_string(), 30, "1234567890".to_string(), Gender::Male).unwrap();
    
    let result = service.deactivate_patient(1);
    assert!(result.is_ok());
    let patient = result.unwrap();
    assert!(!patient.is_active());
    assert_eq!(patient.status, PatientStatus::Inactive);
}

#[test]
fn test_activate_patient() {
    let mut service = create_test_service();
    service.register_patient(1, "John Doe".to_string(), 30, "1234567890".to_string(), Gender::Male).unwrap();
    service.deactivate_patient(1).unwrap();
    
    let result = service.activate_patient(1);
    assert!(result.is_ok());
    let patient = result.unwrap();
    assert!(patient.is_active());
    assert_eq!(patient.status, PatientStatus::Active);
}

#[test]
fn test_get_active_patients() {
    let mut service = create_test_service();
    service.register_patient(1, "John Doe".to_string(), 30, "1234567890".to_string(), Gender::Male).unwrap();
    service.register_patient(2, "Jane Doe".to_string(), 25, "0987654321".to_string(), Gender::Female).unwrap();
    service.deactivate_patient(2).unwrap();
    
    let active = service.get_active_patients();
    assert_eq!(active.len(), 1);
    assert_eq!(active[0].patient_id, 1);
}

#[test]
fn test_get_inactive_patients() {
    let mut service = create_test_service();
    service.register_patient(1, "John Doe".to_string(), 30, "1234567890".to_string(), Gender::Male).unwrap();
    service.register_patient(2, "Jane Doe".to_string(), 25, "0987654321".to_string(), Gender::Female).unwrap();
    service.deactivate_patient(2).unwrap();
    
    let inactive = service.get_inactive_patients();
    assert_eq!(inactive.len(), 1);
    assert_eq!(inactive[0].patient_id, 2);
}

#[test]
fn test_patient_validation() {
    let patient = Patient::new(1, "".to_string(), 30, "1234567890".to_string(), Gender::Male);
    assert!(patient.validate().is_err());
    
    let patient = Patient::new(1, "John".to_string(), 0, "1234567890".to_string(), Gender::Male);
    assert!(patient.validate().is_err());
    
    let patient = Patient::new(1, "John".to_string(), 30, "123".to_string(), Gender::Male);
    assert!(patient.validate().is_err());
    
    let patient = Patient::new(1, "John".to_string(), 30, "1234567890".to_string(), Gender::Male);
    assert!(patient.validate().is_ok());
}

#[test]
fn test_patient_display_info() {
    let patient = Patient::new(1, "John Doe".to_string(), 30, "1234567890".to_string(), Gender::Male);
    patient.display_info();
}