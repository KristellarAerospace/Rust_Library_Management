use hospital_management::errors::HospitalError;
use hospital_management::models::Doctor;
use hospital_management::services::doctor_service;
use hospital_management::storage::HospitalStorage;
use hospital_management::traits::Calculable;

#[test]
fn add_valid_doctor_succeeds() {
    let mut storage = HospitalStorage::new();
    let doctor = Doctor::new(
        1,
        String::from("Dr. Emily Carter"),
        String::from("Cardiology"),
        750.0,
        true,
    );

    let result = doctor_service::add_doctor(&mut storage, doctor);
    assert!(result.is_ok());
    assert_eq!(doctor_service::get_all_doctors(&storage).len(), 1);
}

#[test]
fn add_duplicate_doctor_id_returns_error() {
    let mut storage = HospitalStorage::new();
    let d1 = Doctor::new(
        1,
        String::from("Dr. Emily Carter"),
        String::from("Cardiology"),
        750.0,
        true,
    );
    let d2 = Doctor::new(
        1,
        String::from("Dr. Mark Lee"),
        String::from("Neurology"),
        900.0,
        true,
    );

    doctor_service::add_doctor(&mut storage, d1).unwrap();
    let err = doctor_service::add_doctor(&mut storage, d2).unwrap_err();
    assert!(matches!(err, HospitalError::DuplicateId(_)));
}

#[test]
fn search_update_and_toggle_doctor_availability() {
    let mut storage = HospitalStorage::new();
    doctor_service::add_doctor(
        &mut storage,
        Doctor::new(
            1,
            String::from("Dr. Patel"),
            String::from("Dermatology"),
            500.0,
            true,
        ),
    )
    .unwrap();
    doctor_service::add_doctor(
        &mut storage,
        Doctor::new(
            2,
            String::from("Dr. Gomez"),
            String::from("Cardiology"),
            800.0,
            true,
        ),
    )
    .unwrap();

    let cardio = doctor_service::search_doctors_by_specialization(&storage, "cardio");
    assert_eq!(cardio.len(), 1);
    assert_eq!(cardio[0].doctor_id, 2);
    assert!((cardio[0].calculate_fee() - 800.0).abs() < f64::EPSILON);

    doctor_service::change_doctor_availability(&mut storage, 1, false).unwrap();
    let doc1 = doctor_service::search_doctor_by_id(&storage, 1).unwrap();
    assert!(!doc1.availability);

    doctor_service::update_doctor(
        &mut storage,
        1,
        String::from("Dr. A. Patel"),
        String::from("Dermatology"),
        550.0,
        true,
    )
    .unwrap();
    let doc1_updated = doctor_service::search_doctor_by_id(&storage, 1).unwrap();
    assert_eq!(doc1_updated.name, "Dr. A. Patel");
    assert!(doc1_updated.availability);
    assert!((doc1_updated.consultation_fee - 550.0).abs() < f64::EPSILON);
}

#[test]
fn add_doctor_with_invalid_fee_fails_validation() {
    let mut storage = HospitalStorage::new();
    let bad_doctor = Doctor::new(
        5,
        String::from("Dr. Zero"),
        String::from("General"),
        -100.0,
        true,
    );
    let err = doctor_service::add_doctor(&mut storage, bad_doctor).unwrap_err();
    assert!(matches!(err, HospitalError::ValidationError(_)));
}
