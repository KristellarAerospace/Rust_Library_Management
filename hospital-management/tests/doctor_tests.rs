use hospital_management::errors::HospitalError;
use hospital_management::models::Doctor;
use hospital_management::services::DoctorService;
use hospital_management::storage::HospitalStorage;
use hospital_management::traits::{Calculable, Validatable};

fn sample_doctor(id: u32, name: &str, specialization: &str, available: bool) -> Doctor {
    Doctor::new(
        id,
        name.to_string(),
        specialization.to_string(),
        750.0,
        available,
    )
}

#[test]
fn add_valid_doctor_succeeds() {
    let mut storage = HospitalStorage::new();
    let result = DoctorService::add_doctor(
        &mut storage,
        sample_doctor(101, "Vikram Rao", "Cardiology", true),
    );
    assert!(result.is_ok());
    assert_eq!(DoctorService::get_all_doctors(&storage).len(), 1);
}

#[test]
fn add_duplicate_doctor_id_returns_error() {
    let mut storage = HospitalStorage::new();
    DoctorService::add_doctor(
        &mut storage,
        sample_doctor(101, "Vikram Rao", "Cardiology", true),
    )
    .unwrap();
    let result = DoctorService::add_doctor(
        &mut storage,
        sample_doctor(101, "Other Doctor", "Neurology", true),
    );
    assert!(matches!(result, Err(HospitalError::DuplicateId(_))));
}

#[test]
fn search_doctors_by_id_and_specialization() {
    let mut storage = HospitalStorage::new();
    DoctorService::add_doctor(
        &mut storage,
        sample_doctor(101, "Vikram Rao", "Cardiology", true),
    )
    .unwrap();
    DoctorService::add_doctor(
        &mut storage,
        sample_doctor(102, "Ananya Iyer", "Dermatology", true),
    )
    .unwrap();

    assert_eq!(
        DoctorService::find_doctor_by_id(&storage, 102).unwrap().name,
        "Ananya Iyer"
    );
    assert!(DoctorService::find_doctor_by_id(&storage, 999).is_none());

    let cardio = DoctorService::find_doctors_by_specialization(&storage, "cardiology");
    assert_eq!(cardio.len(), 1);
    assert_eq!(cardio[0].doctor_id, 101);
}

#[test]
fn update_doctor_and_change_availability() {
    let mut storage = HospitalStorage::new();
    let doc = sample_doctor(101, "Vikram Rao", "Cardiology", true);
    assert_eq!(doc.calculate_fee(), 750.0);
    assert!(doc.validate().is_ok());

    DoctorService::add_doctor(&mut storage, doc).unwrap();
    DoctorService::update_doctor(&mut storage, 101, None, None, Some(900.0)).unwrap();
    DoctorService::change_doctor_availability(&mut storage, 101, false).unwrap();

    let updated = DoctorService::find_doctor_by_id(&storage, 101).unwrap();
    assert_eq!(updated.consultation_fee, 900.0);
    assert!(!updated.availability);
}
