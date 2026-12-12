use hospital_management::errors::HospitalError;
use hospital_management::models::Doctor;
use hospital_management::services::{DoctorService, DoctorUpdate};

fn sample_doctor(id: u32, specialization: &str) -> Doctor {
    Doctor::new(id, "Dr. Sen", specialization, 500.0, true)
}

#[test]
fn add_valid_doctor_succeeds() {
    let mut service = DoctorService::new();
    assert!(service.add(sample_doctor(1, "Cardiology")).is_ok());
    assert_eq!(service.all().len(), 1);
}

#[test]
fn add_duplicate_doctor_id_fails() {
    let mut service = DoctorService::new();
    service.add(sample_doctor(1, "Cardiology")).unwrap();
    let result = service.add(sample_doctor(1, "Neurology"));
    assert_eq!(result, Err(HospitalError::DuplicateDoctorId(1)));
}

#[test]
fn add_doctor_with_invalid_fee_fails() {
    let mut service = DoctorService::new();
    let doctor = Doctor::new(1, "Dr. Sen", "Cardiology", 0.0, true);
    assert!(matches!(
        service.add(doctor),
        Err(HospitalError::ValidationError(_))
    ));
}

#[test]
fn search_doctor_by_id_and_unknown_id() {
    let mut service = DoctorService::new();
    service.add(sample_doctor(3, "Cardiology")).unwrap();
    assert!(service.find(3).is_some());
    assert!(service.find(99).is_none());
}

#[test]
fn search_and_group_doctors_by_specialization() {
    let mut service = DoctorService::new();
    service.add(sample_doctor(1, "Cardiology")).unwrap();
    service.add(sample_doctor(2, "Dermatology")).unwrap();
    service.add(sample_doctor(3, "cardiology")).unwrap();
    assert_eq!(service.search_by_specialization("cardio").len(), 2);
    assert_eq!(service.list_by_specialization("DERMATOLOGY").len(), 1);
    assert_eq!(service.specializations().len(), 2);
}

#[test]
fn change_doctor_availability() {
    let mut service = DoctorService::new();
    service.add(sample_doctor(1, "Cardiology")).unwrap();
    service.set_availability(1, false).unwrap();
    assert!(!service.find(1).unwrap().availability);
    assert_eq!(
        service.set_availability(9, true),
        Err(HospitalError::DoctorNotFound(9))
    );
}

#[test]
fn update_doctor_fee() {
    let mut service = DoctorService::new();
    service.add(sample_doctor(1, "Cardiology")).unwrap();
    let changes = DoctorUpdate {
        consultation_fee: Some(750.0),
        ..Default::default()
    };
    service.update(1, changes).unwrap();
    assert_eq!(service.find(1).unwrap().consultation_fee, 750.0);
}
