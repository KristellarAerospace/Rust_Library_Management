
use week2::errors::HospitalError;
use week2::models::Doctor;
use week2::services::DoctorService;
use week2::storage::HospitalStorage;

fn create_test_doctor(id: u32, name: &str) -> Doctor {
    Doctor {
        doctor_id: id,
        name: name.to_string(),
        specialization: "Cardiology".to_string(),
        consultation_fee: 500.0,
        availability: true,
    }
}

// Test 1: Register a valid doctor
#[test]
fn test_add_valid_doctor() {
    let mut storage = HospitalStorage::default();

    let doctor = create_test_doctor(1, "Dr. Sharma");

    let result = DoctorService::add_doctor(&mut storage, doctor);

    assert!(result.is_ok());
    assert_eq!(storage.doctors.len(), 1);
}

// Test 2: Reject duplicate doctor ID
#[test]
fn test_add_duplicate_doctor_id() {
    let mut storage = HospitalStorage::default();

    let doctor1 = create_test_doctor(1, "Dr. Sharma");
    let doctor2 = create_test_doctor(1, "Dr. Mehta");

    DoctorService::add_doctor(&mut storage, doctor1).unwrap();

    let result = DoctorService::add_doctor(&mut storage, doctor2);

    assert_eq!(result, Err(HospitalError::DuplicateDoctorId));
    assert_eq!(storage.doctors.len(), 1);
}

// Test 3: Search for an existing doctor
#[test]
fn test_search_existing_doctor() {
    let mut storage = HospitalStorage::default();

    let doctor = create_test_doctor(1, "Dr. Sharma");

    DoctorService::add_doctor(&mut storage, doctor).unwrap();

    let result = DoctorService::search_doctor_by_id(&storage, 1);

    assert!(result.is_some());
    assert_eq!(result.unwrap().name, "Dr. Sharma");
}

// Test 4: Search for a nonexistent doctor
#[test]
fn test_search_nonexistent_doctor() {
    let storage = HospitalStorage::default();

    let result = DoctorService::search_doctor_by_id(&storage, 999);

    assert!(result.is_none());
}

// Test 5: Update doctor details
#[test]
fn test_update_doctor_details() {
    let mut storage = HospitalStorage::default();

    let doctor = create_test_doctor(1, "Dr. Sharma");

    DoctorService::add_doctor(&mut storage, doctor).unwrap();

    let result = DoctorService::update_doctor(
        &mut storage,
        1,
        "Dr. Sharma Updated".to_string(),
        "Neurology".to_string(),
        800.0,
    );

    assert!(result.is_ok());

    let updated = DoctorService::search_doctor_by_id(&storage, 1).unwrap();

    assert_eq!(updated.name, "Dr. Sharma Updated");
    assert_eq!(updated.specialization, "Neurology");
    assert_eq!(updated.consultation_fee, 800.0);
}

// Test 6: Change doctor availability
#[test]
fn test_change_doctor_availability() {
    let mut storage = HospitalStorage::default();

    let doctor = create_test_doctor(1, "Dr. Sharma");

    DoctorService::add_doctor(&mut storage, doctor).unwrap();

    let result =
        DoctorService::change_doctor_availability(&mut storage, 1, false);

    assert!(result.is_ok());

    let updated = DoctorService::search_doctor_by_id(&storage, 1).unwrap();

    assert!(!updated.availability);
}

// Test 7: Search doctors by specialization
#[test]
fn test_search_doctors_by_specialization() {
    let mut storage = HospitalStorage::default();

    let doctor1 = create_test_doctor(1, "Dr. Sharma");

    let mut doctor2 = create_test_doctor(2, "Dr. Mehta");
    doctor2.specialization = "Neurology".to_string();

    DoctorService::add_doctor(&mut storage, doctor1).unwrap();
    DoctorService::add_doctor(&mut storage, doctor2).unwrap();

    let results =
        DoctorService::search_doctors_by_specialization(
            &storage,
            "cardiology",
        );

    assert_eq!(results.len(), 1);
    assert_eq!(results[0].doctor_id, 1);
}
