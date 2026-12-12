use hospital_management::models::Doctor;
use hospital_management::services::DoctorService;
use hospital_management::traits::{Validatable, DisplayInfo};
use std::fs;

fn clear_storage() {
    let _ = fs::remove_file("data/patients.json");
    let _ = fs::remove_file("data/doctors.json");
    let _ = fs::remove_file("data/appointments.json");
}

fn create_test_service() -> DoctorService {
    clear_storage();
    DoctorService::new()
}

#[test]
fn test_add_valid_doctor() {
    let mut service = create_test_service();
    let result = service.add_doctor(1, "Dr. Smith".to_string(), "Cardiology".to_string(), 150.0);
    assert!(result.is_ok());
    assert_eq!(result.unwrap().doctor_id, 1);
}

#[test]
fn test_add_duplicate_doctor_id() {
    let mut service = create_test_service();
    service.add_doctor(1, "Dr. Smith".to_string(), "Cardiology".to_string(), 150.0).unwrap();
    let result = service.add_doctor(1, "Dr. Jones".to_string(), "Neurology".to_string(), 200.0);
    assert!(result.is_err());
}

#[test]
fn test_search_doctor_by_id() {
    let mut service = create_test_service();
    service.add_doctor(1, "Dr. Smith".to_string(), "Cardiology".to_string(), 150.0).unwrap();
    let doctor = service.find_doctor_by_id(1);
    assert!(doctor.is_some());
    assert_eq!(doctor.unwrap().name, "Dr. Smith");
}

#[test]
fn test_search_invalid_doctor_id() {
    let service = create_test_service();
    let doctor = service.find_doctor_by_id(999);
    assert!(doctor.is_none());
}

#[test]
fn test_search_doctors_by_specialization() {
    let mut service = create_test_service();
    service.add_doctor(1, "Dr. Smith".to_string(), "Cardiology".to_string(), 150.0).unwrap();
    service.add_doctor(2, "Dr. Jones".to_string(), "Neurology".to_string(), 200.0).unwrap();
    service.add_doctor(3, "Dr. Brown".to_string(), "Cardiology".to_string(), 180.0).unwrap();
    
    let results = service.search_doctors_by_specialization("Cardiology");
    assert_eq!(results.len(), 2);
}

#[test]
fn test_update_doctor() {
    let mut service = create_test_service();
    service.add_doctor(1, "Dr. Smith".to_string(), "Cardiology".to_string(), 150.0).unwrap();
    
    let result = service.update_doctor(1, Some("Dr. John Smith".to_string()), Some("Neurology".to_string()), Some(200.0));
    assert!(result.is_ok());
    let doctor = result.unwrap();
    assert_eq!(doctor.name, "Dr. John Smith");
    assert_eq!(doctor.specialization, "Neurology");
    assert_eq!(doctor.consultation_fee, 200.0);
}

#[test]
fn test_set_doctor_availability() {
    let mut service = create_test_service();
    service.add_doctor(1, "Dr. Smith".to_string(), "Cardiology".to_string(), 150.0).unwrap();
    
    let result = service.set_doctor_availability(1, false);
    assert!(result.is_ok());
    assert!(!result.unwrap().is_available());
    
    let result = service.set_doctor_availability(1, true);
    assert!(result.is_ok());
    assert!(result.unwrap().is_available());
}

#[test]
fn test_get_available_doctors() {
    let mut service = create_test_service();
    service.add_doctor(1, "Dr. Smith".to_string(), "Cardiology".to_string(), 150.0).unwrap();
    service.add_doctor(2, "Dr. Jones".to_string(), "Neurology".to_string(), 200.0).unwrap();
    service.set_doctor_availability(2, false).unwrap();
    
    let available = service.get_available_doctors();
    assert_eq!(available.len(), 1);
    assert_eq!(available[0].doctor_id, 1);
}

#[test]
fn test_doctor_validation() {
    let doctor = Doctor::new(1, "".to_string(), "Cardiology".to_string(), 150.0);
    assert!(doctor.validate().is_err());
    
    let doctor = Doctor::new(1, "Dr. Smith".to_string(), "".to_string(), 150.0);
    assert!(doctor.validate().is_err());
    
    let doctor = Doctor::new(1, "Dr. Smith".to_string(), "Cardiology".to_string(), -10.0);
    assert!(doctor.validate().is_err());
    
    let doctor = Doctor::new(1, "Dr. Smith".to_string(), "Cardiology".to_string(), 150.0);
    assert!(doctor.validate().is_ok());
}

#[test]
fn test_doctor_display_info() {
    let doctor = Doctor::new(1, "Dr. Smith".to_string(), "Cardiology".to_string(), 150.0);
    doctor.display_info();
}