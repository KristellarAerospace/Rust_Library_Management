
use week_2::errors::HospitalError;
use week_2::models::doctor::Doctor;
use week_2::services::doctor_service::DoctorService;

fn sample_doctor(id: u32) -> Doctor {
    Doctor {
        doctor_id: id,
        name: "Dr. Amit Roy".to_string(),
        specialization: "Cardiology".to_string(),
        consultation_fee: 800.0,
        availability: true,
    }
}

#[test]
fn test_add_doctor() {
    let mut service = DoctorService::new();

    assert_eq!(service.add_doctor(sample_doctor(201)), Ok(()));
    assert_eq!(service.all_doctors().len(), 1);
}

#[test]
fn test_duplicate_doctor_id() {
    let mut service = DoctorService::new();

    service.add_doctor(sample_doctor(201)).unwrap();

    assert_eq!(
        service.add_doctor(sample_doctor(201)),
        Err(HospitalError::DuplicateDoctorId)
    );
}

#[test]
fn test_invalid_doctor() {
    let mut service = DoctorService::new();

    let mut doctor = sample_doctor(201);
    doctor.consultation_fee = -100.0;

    assert_eq!(
        service.add_doctor(doctor),
        Err(HospitalError::InvalidDoctor)
    );
}

#[test]
fn test_change_doctor_availability() {
    let mut service = DoctorService::new();

    service.add_doctor(sample_doctor(201)).unwrap();

    assert_eq!(service.change_availability(201, false), Ok(()));

    assert!(!service.find_doctor_by_id(201).unwrap().availability);
}

#[test]
fn test_doctor_not_found() {
    let mut service = DoctorService::new();

    assert_eq!(
        service.change_availability(999, false),
        Err(HospitalError::DoctorNotFound)
    );
}
