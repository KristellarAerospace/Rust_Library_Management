mod common;

use common::{doctor, hospital};
use hospital_management::errors::HospitalError;
use hospital_management::services::DoctorService;

#[test]
fn adds_a_valid_doctor() {
    let mut doctors = DoctorService::new();
    assert_eq!(doctors.add(doctor(10, "Cardiology", 800.0)), Ok(()));
    assert_eq!(doctors.find(10).unwrap().specialization, "Cardiology");
}

#[test]
fn rejects_a_duplicate_doctor_id() {
    let (_, mut doctors, _) = hospital();
    assert_eq!(
        doctors.add(doctor(10, "Neurology", 900.0)),
        Err(HospitalError::DuplicateDoctorId(10))
    );
}

#[test]
fn rejects_a_fee_that_is_negative_or_not_a_number() {
    let mut doctors = DoctorService::new();
    for fee in [-1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            doctors.add(doctor(1, "ENT", fee)),
            Err(HospitalError::Validation(_))
        ));
    }
}

#[test]
fn finds_doctors_by_specialization_ignoring_case() {
    let (_, doctors, _) = hospital();
    let found = doctors.by_specialization("cardiology");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].doctor_id, 10);
}

#[test]
fn changing_availability_of_an_unknown_doctor_fails() {
    let (_, mut doctors, _) = hospital();
    assert_eq!(
        doctors.set_availability(99, false),
        Err(HospitalError::DoctorNotFound)
    );
}
