
use week2::models::doctor::Doctor;
use week2::services::doctor_service::{
    add_doctor_record,
    find_doctor_by_id,
};

fn create_doctor(id: u32, name: &str) -> Doctor {
    Doctor::new(
        id,
        name.to_string(),
        "Cardiology".to_string(),
        500.0,
    )
}

#[test]
fn test_add_valid_doctor() {
    let mut doctors = Vec::new();

    let doctor = create_doctor(101, "Dr. Rahul");

    let result = add_doctor_record(&mut doctors, doctor);

    assert!(result.is_ok());
    assert_eq!(doctors.len(), 1);
}

#[test]
fn test_add_duplicate_doctor_id() {
    let mut doctors = Vec::new();

    let doctor1 = create_doctor(101, "Dr. Rahul");
    let doctor2 = create_doctor(101, "Dr. Amit");

    add_doctor_record(&mut doctors, doctor1).unwrap();

    let result = add_doctor_record(&mut doctors, doctor2);

    assert!(result.is_err());
    assert_eq!(doctors.len(), 1);
}

#[test]
fn test_search_existing_doctor() {
    let mut doctors = Vec::new();

    let doctor = create_doctor(101, "Dr. Rahul");

    add_doctor_record(&mut doctors, doctor).unwrap();

    let result = find_doctor_by_id(&doctors, 101);

    assert!(result.is_some());
    assert_eq!(result.unwrap().name, "Dr. Rahul");
}

#[test]
fn test_search_invalid_doctor() {
    let doctors: Vec<Doctor> = Vec::new();

    let result = find_doctor_by_id(&doctors, 999);

    assert!(result.is_none());
}
