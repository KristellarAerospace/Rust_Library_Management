use hospital_management::{Calculable, Doctor, DoctorService, HospitalError, Validatable};

fn sample_doctor(id: u32, name: &str, spec: &str, fee: f64, available: bool) -> Doctor {
    Doctor::new(id, name.to_string(), spec.to_string(), fee, available)
}

#[test]
fn add_valid_doctor_succeeds() {
    let mut service = DoctorService::new();
    let doctor = sample_doctor(101, "Dr. Priya Nair", "Cardiology", 150.0, true);

    assert!(service.add_doctor(doctor.clone()).is_ok());
    assert_eq!(service.get_all_doctors().len(), 1);
    assert_eq!(service.find_by_id(101), Some(&doctor));
    assert_eq!(doctor.calculate_fee(), 150.0);
}

#[test]
fn add_duplicate_doctor_id_returns_error() {
    let mut service = DoctorService::new();
    service
        .add_doctor(sample_doctor(101, "Dr. Priya Nair", "Cardiology", 150.0, true))
        .unwrap();

    let err = service
        .add_doctor(sample_doctor(101, "Dr. Other", "Neurology", 200.0, true))
        .unwrap_err();
    assert_eq!(err, HospitalError::DuplicateDoctorId(101));
}

#[test]
fn search_update_and_toggle_doctor_availability() {
    let mut service = DoctorService::new();
    service
        .add_doctor(sample_doctor(101, "Dr. Priya Nair", "Cardiology", 150.0, true))
        .unwrap();
    service
        .add_doctor(sample_doctor(102, "Dr. Mark Lee", "Dermatology", 95.0, true))
        .unwrap();

    let cardio = service.search_by_specialization("cardio");
    assert_eq!(cardio.len(), 1);
    assert_eq!(cardio[0].doctor_id, 101);

    service
        .update_doctor(102, None, Some("Pediatric Dermatology".to_string()), Some(110.0))
        .unwrap();
    let updated = service.find_by_id(102).unwrap();
    assert_eq!(updated.specialization, "Pediatric Dermatology");
    assert_eq!(updated.consultation_fee, 110.0);

    service.set_availability(101, false).unwrap();
    assert!(!service.find_by_id(101).unwrap().availability);
}

#[test]
fn invalid_doctor_fails_validation() {
    let invalid = sample_doctor(103, "Dr. Bad Fee", "General", -25.0, true);
    assert!(invalid.validate().is_err());

    let mut service = DoctorService::new();
    let res = service.add_doctor(invalid);
    assert!(matches!(res, Err(HospitalError::ValidationError(_))));
}
