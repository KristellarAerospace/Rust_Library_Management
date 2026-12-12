use hospital_management::{
    find_by_id, Gender, HospitalError, Patient, PatientService, PatientStatus, Validatable,
};

fn sample_patient(id: u32, name: &str) -> Patient {
    Patient::new(id, name.to_string(), 32, "555-0101".to_string(), Gender::Female)
}

#[test]
fn register_valid_patient_succeeds() {
    let mut service = PatientService::new();
    let patient = sample_patient(1, "Alice Johnson");

    let result = service.register_patient(patient.clone());
    assert!(result.is_ok());
    assert_eq!(service.get_all_patients().len(), 1);
    assert_eq!(service.find_by_id(1), Some(&patient));
}

#[test]
fn register_duplicate_patient_id_returns_error() {
    let mut service = PatientService::new();
    service
        .register_patient(sample_patient(1, "Alice Johnson"))
        .unwrap();

    let dup = Patient::new(1, "Bob Smith".to_string(), 40, "555-0199".to_string(), Gender::Male);
    let err = service.register_patient(dup).unwrap_err();
    assert_eq!(err, HospitalError::DuplicatePatientId(1));
}

#[test]
fn search_existing_patient_returns_patient() {
    let mut service = PatientService::new();
    let expected = sample_patient(10, "Clara Oswald");
    service.register_patient(expected.clone()).unwrap();

    let found = service.find_by_id(10);
    assert_eq!(found, Some(&expected));

    let generic_found = find_by_id(service.get_all_patients(), 10, |p| p.patient_id);
    assert_eq!(generic_found, Some(&expected));
}

#[test]
fn search_invalid_patient_id_returns_none() {
    let mut service = PatientService::new();
    service
        .register_patient(sample_patient(10, "Clara Oswald"))
        .unwrap();

    assert_eq!(service.find_by_id(999), None);
}

#[test]
fn search_update_deactivate_and_filter_patients() {
    let mut service = PatientService::new();
    service
        .register_patient(sample_patient(1, "Zara Ali"))
        .unwrap();
    service
        .register_patient(Patient::new(
            2,
            "Aaron Patel".to_string(),
            28,
            "555-0122".to_string(),
            Gender::Male,
        ))
        .unwrap();

    // Name search
    let matches = service.search_by_name("aaron");
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].patient_id, 2);

    // Update patient details
    service
        .update_patient(2, Some("Aaron K. Patel".to_string()), Some(29), None, None)
        .unwrap();
    let updated = service.find_by_id(2).unwrap();
    assert_eq!(updated.name, "Aaron K. Patel");
    assert_eq!(updated.age, 29);

    // Deactivate and filter active/inactive
    service.deactivate_patient(1).unwrap();
    assert_eq!(service.find_by_id(1).unwrap().status, PatientStatus::Inactive);
    assert_eq!(service.get_active_patients().len(), 1);
    assert_eq!(service.get_inactive_patients().len(), 1);

    // Sorted by name
    let sorted = service.get_patients_sorted_by_name();
    assert_eq!(sorted[0].patient_id, 2);
    assert_eq!(sorted[1].patient_id, 1);
}

#[test]
fn invalid_patient_fails_validation() {
    let bad_patient = Patient::new(0, "".to_string(), 0, "12".to_string(), Gender::Other);
    assert!(bad_patient.validate().is_err());

    let mut service = PatientService::new();
    let res = service.register_patient(bad_patient);
    assert!(matches!(res, Err(HospitalError::ValidationError(_))));
}
