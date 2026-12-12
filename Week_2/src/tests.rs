
use crate::errors::HospitalError;
use crate::models::appointment::{Appointment, AppointmentStatus};
use crate::models::doctor::Doctor;
use crate::models::patient::{Gender, Patient, PatientStatus};
use crate::services::appointment_service::AppointmentService;
use crate::services::doctor_service::DoctorService;
use crate::services::patient_service::PatientService;

// ---------------- SAMPLE DATA ----------------

fn sample_patient(id: u32) -> Patient {
    Patient {
        patient_id: id,
        name: "Rahul Sharma".to_string(),
        age: 25,
        phone: "9876543210".to_string(),
        gender: Gender::Male,
        status: PatientStatus::Active,
    }
}

fn sample_doctor(id: u32) -> Doctor {
    Doctor {
        doctor_id: id,
        name: "Dr. Amit Roy".to_string(),
        specialization: "Cardiology".to_string(),
        consultation_fee: 800.0,
        availability: true,
    }
}

fn sample_appointment(
    id: u32,
    patient_id: u32,
    doctor_id: u32,
) -> Appointment {
    Appointment {
        appointment_id: id,
        patient_id,
        doctor_id,
        date: "2026-12-15".to_string(),
        time: "10:00 AM".to_string(),
        status: AppointmentStatus::Scheduled,
    }
}

// ---------------- PATIENT TESTS ----------------

#[test]
fn test_add_patient_success() {
    let mut service = PatientService::new();

    let result = service.add_patient(sample_patient(101));

    assert_eq!(result, Ok(()));
    assert_eq!(service.all_patients().len(), 1);
}

#[test]
fn test_duplicate_patient_id() {
    let mut service = PatientService::new();

    service.add_patient(sample_patient(101)).unwrap();

    let result = service.add_patient(sample_patient(101));

    assert_eq!(result, Err(HospitalError::DuplicatePatientId));
}

#[test]
fn test_invalid_patient_details() {
    let mut service = PatientService::new();

    let mut patient = sample_patient(101);
    patient.phone = "12345".to_string();

    let result = service.add_patient(patient);

    assert_eq!(result, Err(HospitalError::InvalidPatient));
}

#[test]
fn test_deactivate_patient() {
    let mut service = PatientService::new();

    service.add_patient(sample_patient(101)).unwrap();

    let result = service.deactivate_patient(101);

    assert_eq!(result, Ok(()));
    assert_eq!(
        service.find_patient_by_id(101).unwrap().status,
        PatientStatus::Inactive
    );
}

#[test]
fn test_deactivate_nonexistent_patient() {
    let mut service = PatientService::new();

    let result = service.deactivate_patient(999);

    assert_eq!(result, Err(HospitalError::PatientNotFound));
}

// ---------------- DOCTOR TESTS ----------------

#[test]
fn test_add_doctor_success() {
    let mut service = DoctorService::new();

    let result = service.add_doctor(sample_doctor(201));

    assert_eq!(result, Ok(()));
    assert_eq!(service.all_doctors().len(), 1);
}

#[test]
fn test_duplicate_doctor_id() {
    let mut service = DoctorService::new();

    service.add_doctor(sample_doctor(201)).unwrap();

    let result = service.add_doctor(sample_doctor(201));

    assert_eq!(result, Err(HospitalError::DuplicateDoctorId));
}

#[test]
fn test_invalid_doctor_details() {
    let mut service = DoctorService::new();

    let mut doctor = sample_doctor(201);
    doctor.consultation_fee = -100.0;

    let result = service.add_doctor(doctor);

    assert_eq!(result, Err(HospitalError::InvalidDoctor));
}

#[test]
fn test_change_doctor_availability() {
    let mut service = DoctorService::new();

    service.add_doctor(sample_doctor(201)).unwrap();

    let result = service.change_availability(201, false);

    assert_eq!(result, Ok(()));
    assert_eq!(
        service.find_doctor_by_id(201).unwrap().availability,
        false
    );
}

// ---------------- APPOINTMENT TESTS ----------------

#[test]
fn test_book_appointment_success() {
    let mut patient_service = PatientService::new();
    let mut doctor_service = DoctorService::new();
    let mut appointment_service = AppointmentService::new();

    patient_service.add_patient(sample_patient(101)).unwrap();
    doctor_service.add_doctor(sample_doctor(201)).unwrap();

    let result = appointment_service.book_appointment(
        sample_appointment(301, 101, 201),
        patient_service.all_patients(),
        doctor_service.all_doctors(),
    );

    assert_eq!(result, Ok(()));
    assert_eq!(appointment_service.all_appointments().len(), 1);
}

#[test]
fn test_duplicate_appointment_id() {
    let mut patient_service = PatientService::new();
    let mut doctor_service = DoctorService::new();
    let mut appointment_service = AppointmentService::new();

    patient_service.add_patient(sample_patient(101)).unwrap();
    doctor_service.add_doctor(sample_doctor(201)).unwrap();

    appointment_service.book_appointment(
        sample_appointment(301, 101, 201),
        patient_service.all_patients(),
        doctor_service.all_doctors(),
    ).unwrap();

    let result = appointment_service.book_appointment(
        sample_appointment(301, 101, 201),
        patient_service.all_patients(),
        doctor_service.all_doctors(),
    );

    assert_eq!(result, Err(HospitalError::DuplicateAppointmentId));
}

#[test]
fn test_prevent_double_booking() {
    let mut patient_service = PatientService::new();
    let mut doctor_service = DoctorService::new();
    let mut appointment_service = AppointmentService::new();

    patient_service.add_patient(sample_patient(101)).unwrap();

    let mut second_patient = sample_patient(102);
    second_patient.name = "Priya Sharma".to_string();
    patient_service.add_patient(second_patient).unwrap();

    doctor_service.add_doctor(sample_doctor(201)).unwrap();

    appointment_service.book_appointment(
        sample_appointment(301, 101, 201),
        patient_service.all_patients(),
        doctor_service.all_doctors(),
    ).unwrap();

    let result = appointment_service.book_appointment(
        sample_appointment(302, 102, 201),
        patient_service.all_patients(),
        doctor_service.all_doctors(),
    );

    assert_eq!(result, Err(HospitalError::SlotAlreadyBooked));
}

#[test]
fn test_booking_with_inactive_patient() {
    let mut patient_service = PatientService::new();
    let mut doctor_service = DoctorService::new();
    let mut appointment_service = AppointmentService::new();

    patient_service.add_patient(sample_patient(101)).unwrap();
    patient_service.deactivate_patient(101).unwrap();
    doctor_service.add_doctor(sample_doctor(201)).unwrap();

    let result = appointment_service.book_appointment(
        sample_appointment(301, 101, 201),
        patient_service.all_patients(),
        doctor_service.all_doctors(),
    );

    assert_eq!(result, Err(HospitalError::PatientInactive));
}

#[test]
fn test_booking_with_unavailable_doctor() {
    let mut patient_service = PatientService::new();
    let mut doctor_service = DoctorService::new();
    let mut appointment_service = AppointmentService::new();

    patient_service.add_patient(sample_patient(101)).unwrap();
    doctor_service.add_doctor(sample_doctor(201)).unwrap();
    doctor_service.change_availability(201, false).unwrap();

    let result = appointment_service.book_appointment(
        sample_appointment(301, 101, 201),
        patient_service.all_patients(),
        doctor_service.all_doctors(),
    );

    assert_eq!(result, Err(HospitalError::DoctorUnavailable));
}

#[test]
fn test_reschedule_appointment() {
    let mut patient_service = PatientService::new();
    let mut doctor_service = DoctorService::new();
    let mut appointment_service = AppointmentService::new();

    patient_service.add_patient(sample_patient(101)).unwrap();
    doctor_service.add_doctor(sample_doctor(201)).unwrap();

    appointment_service.book_appointment(
        sample_appointment(301, 101, 201),
        patient_service.all_patients(),
        doctor_service.all_doctors(),
    ).unwrap();

    let result = appointment_service.reschedule_appointment(
        301,
        "2026-12-16".to_string(),
        "11:00 AM".to_string(),
        doctor_service.all_doctors(),
    );

    assert_eq!(result, Ok(()));

    let appointment =
        appointment_service.find_appointment_by_id(301).unwrap();

    assert_eq!(appointment.date, "2026-12-16");
    assert_eq!(appointment.time, "11:00 AM");
}

#[test]
fn test_cancel_appointment() {
    let mut patient_service = PatientService::new();
    let mut doctor_service = DoctorService::new();
    let mut appointment_service = AppointmentService::new();

    patient_service.add_patient(sample_patient(101)).unwrap();
    doctor_service.add_doctor(sample_doctor(201)).unwrap();

    appointment_service.book_appointment(
        sample_appointment(301, 101, 201),
        patient_service.all_patients(),
        doctor_service.all_doctors(),
    ).unwrap();

    let result = appointment_service.cancel_appointment(301);

    assert_eq!(result, Ok(()));

    assert_eq!(
        appointment_service
            .find_appointment_by_id(301)
            .unwrap()
            .status,
        AppointmentStatus::Cancelled
    );
}

#[test]
fn test_cancel_completed_appointment() {
    let mut patient_service = PatientService::new();
    let mut doctor_service = DoctorService::new();
    let mut appointment_service = AppointmentService::new();

    patient_service.add_patient(sample_patient(101)).unwrap();
    doctor_service.add_doctor(sample_doctor(201)).unwrap();

    appointment_service.book_appointment(
        sample_appointment(301, 101, 201),
        patient_service.all_patients(),
        doctor_service.all_doctors(),
    ).unwrap();

    appointment_service.complete_appointment(301).unwrap();

    let result = appointment_service.cancel_appointment(301);

    assert_eq!(
        result,
        Err(HospitalError::AppointmentAlreadyCompleted)
    );
}

#[test]
fn test_complete_cancelled_appointment() {
    let mut patient_service = PatientService::new();
    let mut doctor_service = DoctorService::new();
    let mut appointment_service = AppointmentService::new();

    patient_service.add_patient(sample_patient(101)).unwrap();
    doctor_service.add_doctor(sample_doctor(201)).unwrap();

    appointment_service.book_appointment(
        sample_appointment(301, 101, 201),
        patient_service.all_patients(),
        doctor_service.all_doctors(),
    ).unwrap();

    appointment_service.cancel_appointment(301).unwrap();

    let result = appointment_service.complete_appointment(301);

    assert_eq!(
        result,
        Err(HospitalError::InvalidAppointmentStatus)
    );
}

#[test]
fn test_complete_appointment_twice() {
    let mut patient_service = PatientService::new();
    let mut doctor_service = DoctorService::new();
    let mut appointment_service = AppointmentService::new();

    patient_service.add_patient(sample_patient(101)).unwrap();
    doctor_service.add_doctor(sample_doctor(201)).unwrap();

    appointment_service.book_appointment(
        sample_appointment(301, 101, 201),
        patient_service.all_patients(),
        doctor_service.all_doctors(),
    ).unwrap();

    appointment_service.complete_appointment(301).unwrap();

    let result = appointment_service.complete_appointment(301);

    assert_eq!(
        result,
        Err(HospitalError::AppointmentAlreadyCompleted)
    );
}
