//! Integration tests for doctor records.

use hospital_management::errors::HospitalError;
use hospital_management::models::Doctor;
use hospital_management::storage::Storage;
use hospital_management::traits::Calculable;

#[test]
fn add_valid_doctor() {
    let mut h = Storage::default();
    assert_eq!(
        h.add_doctor(Doctor::new(10, "Dr. Rao", "Cardiology", 500.0)),
        Ok(())
    );
    assert_eq!(h.doctor(10).map(Calculable::calculate_fee), Some(500.0));
}

#[test]
fn add_duplicate_or_invalid_doctor_fails() {
    let mut h = Storage::default();
    h.add_doctor(Doctor::new(10, "Dr. Rao", "Cardiology", 500.0))
        .unwrap();
    assert_eq!(
        h.add_doctor(Doctor::new(10, "Dr. Sen", "Neurology", 700.0)),
        Err(HospitalError::DuplicateId(10))
    );
    assert!(matches!(
        h.add_doctor(Doctor::new(11, "Dr. Sen", "Neurology", -1.0)),
        Err(HospitalError::Invalid(_))
    ));
}

#[test]
fn filter_by_specialization_and_toggle_availability() {
    let mut h = Storage::default();
    h.add_doctor(Doctor::new(10, "Dr. Rao", "Cardiology", 500.0))
        .unwrap();
    h.add_doctor(Doctor::new(11, "Dr. Sen", "Neurology", 700.0))
        .unwrap();
    assert_eq!(h.doctors_by_specialization("cardiology").len(), 1);
    h.set_doctor_availability(11, false).unwrap();
    assert!(!h.doctor(11).unwrap().availability);
    assert_eq!(
        h.set_doctor_availability(99, true),
        Err(HospitalError::DoctorNotFound)
    );
}
