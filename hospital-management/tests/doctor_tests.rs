use hospital_management::errors::HospitalError;
use hospital_management::models::Doctor;
use hospital_management::services::doctor_service::DoctorService;
use hospital_management::storage::HospitalStorage;
use hospital_management::traits::{Calculable, DisplayInfo};

#[test]
fn add_valid_doctor_succeeds() {
    let mut storage = HospitalStorage::new();
    let doctor = Doctor::new(201, "Dr. Priya Nair", "Cardiology", 150.0, true);

    let added = DoctorService::add_doctor(&mut storage, doctor).expect("valid doctor should add");

    assert_eq!(added.doctor_id, 201);
    assert_eq!(added.name, "Dr. Priya Nair");
    assert_eq!(added.specialization, "Cardiology");
    assert!((added.calculate_fee() - 150.0).abs() < f64::EPSILON);
    assert!(added.display_info().contains("Cardiology"));
    assert_eq!(DoctorService::get_all_doctors(&storage).len(), 1);
}

#[test]
fn add_duplicate_doctor_id_is_rejected() {
    let mut storage = HospitalStorage::new();
    DoctorService::add_doctor(
        &mut storage,
        Doctor::new(201, "Dr. Priya Nair", "Cardiology", 150.0, true),
    )
    .unwrap();

    let result = DoctorService::add_doctor(
        &mut storage,
        Doctor::new(201, "Dr. John Lee", "Neurology", 200.0, true),
    );

    assert_eq!(result, Err(HospitalError::DuplicateDoctorId(201)));
    assert_eq!(DoctorService::get_all_doctors(&storage).len(), 1);
}

#[test]
fn add_doctor_with_invalid_fee_or_empty_fields_is_rejected() {
    let mut storage = HospitalStorage::new();

    let zero_fee = DoctorService::add_doctor(
        &mut storage,
        Doctor::new(201, "Dr. Priya Nair", "Cardiology", 0.0, true),
    );
    assert!(matches!(zero_fee, Err(HospitalError::InvalidInput(_))));

    let empty_spec = DoctorService::add_doctor(
        &mut storage,
        Doctor::new(202, "Dr. Priya Nair", "   ", 100.0, true),
    );
    assert!(matches!(empty_spec, Err(HospitalError::InvalidInput(_))));
    assert!(DoctorService::get_all_doctors(&storage).is_empty());
}

#[test]
fn search_doctors_by_id_and_specialization() {
    let mut storage = HospitalStorage::new();
    DoctorService::add_doctor(
        &mut storage,
        Doctor::new(201, "Dr. Priya Nair", "Cardiology", 150.0, true),
    )
    .unwrap();
    DoctorService::add_doctor(
        &mut storage,
        Doctor::new(202, "Dr. Mark Chen", "Neurology", 200.0, true),
    )
    .unwrap();
    DoctorService::add_doctor(
        &mut storage,
        Doctor::new(203, "Dr. Sara Patel", "Pediatric Cardiology", 175.0, false),
    )
    .unwrap();

    let by_id = DoctorService::find_doctor_by_id(&storage, 202).expect("doctor should exist");
    assert_eq!(by_id.name, "Dr. Mark Chen");

    let cardio = DoctorService::search_doctors_by_specialization(&storage, "cardio").unwrap();
    assert_eq!(cardio.len(), 2);
}

#[test]
fn update_doctor_and_change_availability() {
    let mut storage = HospitalStorage::new();
    DoctorService::add_doctor(
        &mut storage,
        Doctor::new(201, "Dr. Priya Nair", "Cardiology", 150.0, true),
    )
    .unwrap();

    // Failed update must not alter stored doctor.
    let bad = DoctorService::update_doctor(&mut storage, 201, "Dr. Priya", "Cardiology", -50.0);
    assert!(matches!(bad, Err(HospitalError::InvalidInput(_))));
    assert!(
        (DoctorService::find_doctor_by_id(&storage, 201)
            .unwrap()
            .consultation_fee
            - 150.0)
            .abs()
            < f64::EPSILON
    );

    // Valid update preserves availability.
    DoctorService::update_doctor(
        &mut storage,
        201,
        "Dr. Priya Nair-Rao",
        "Interventional Cardiology",
        180.0,
    )
    .unwrap();
    let updated = DoctorService::find_doctor_by_id(&storage, 201).unwrap();
    assert_eq!(updated.name, "Dr. Priya Nair-Rao");
    assert!(updated.availability);

    // Availability toggle works independently.
    DoctorService::set_doctor_availability(&mut storage, 201, false).unwrap();
    assert!(
        !DoctorService::find_doctor_by_id(&storage, 201)
            .unwrap()
            .availability
    );
    assert!(DoctorService::get_available_doctors(&storage).is_empty());
}
