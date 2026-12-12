use week2::errors::HospitalError;

use week2::models::patient::{
    Gender,
    Patient,
    PatientStatus,
};

use week2::models::doctor::Doctor;

use week2::models::appointment::{
    Appointment,
    AppointmentStatus,
};

use week2::services::appointment_services::{
    book_appointment_record,
    reschedule_appointment_record,
    cancel_appointment_record,
    complete_appointment_record,
};

fn create_patient() -> Patient {
    Patient::new(
        1,
        "Rahul".to_string(),
        25,
        "9876543210".to_string(),
        Gender::Male,
    )
}

fn create_doctor() -> Doctor {
    Doctor::new(
        101,
        "Dr. Amit".to_string(),
        "Cardiology".to_string(),
        500.0,
    )
}

fn create_appointment(id: u32, date: &str, time: &str) -> Appointment {
    Appointment::new(
        id,
        1,
        101,
        date.to_string(),
        time.to_string(),
    )
}

#[test]
fn test_book_valid_appointment() {
    let patients = vec![create_patient()];
    let doctors = vec![create_doctor()];
    let mut appointments = Vec::new();

    let appointment = create_appointment(1, "2026-12-15", "10:00");

    let result = book_appointment_record(
        &mut appointments,
        &patients,
        &doctors,
        appointment,
    );

    assert!(result.is_ok());
    assert_eq!(appointments.len(), 1);
}

#[test]
fn test_book_appointment_for_inactive_patient() {
    let mut patient = create_patient();
    patient.status = PatientStatus::Inactive;

    let patients = vec![patient];
    let doctors = vec![create_doctor()];
    let mut appointments = Vec::new();

    let appointment = create_appointment(1, "2026-12-15", "10:00");

    let result = book_appointment_record(
        &mut appointments,
        &patients,
        &doctors,
        appointment,
    );

    assert_eq!(result, Err(HospitalError::PatientInactive));
}

#[test]
fn test_book_appointment_with_unavailable_doctor() {
    let patients = vec![create_patient()];

    let mut doctor = create_doctor();
    doctor.availability = false;

    let doctors = vec![doctor];
    let mut appointments = Vec::new();

    let appointment = create_appointment(1, "2026-12-15", "10:00");

    let result = book_appointment_record(
        &mut appointments,
        &patients,
        &doctors,
        appointment,
    );

    assert_eq!(result, Err(HospitalError::DoctorUnavailable));
}

#[test]
fn test_book_occupied_doctor_slot() {
    let patients = vec![create_patient()];
    let doctors = vec![create_doctor()];
    let mut appointments = vec![
        create_appointment(1, "2026-12-15", "10:00"),
    ];

    let new_appointment = create_appointment(2, "2026-12-15", "10:00");

    let result = book_appointment_record(
        &mut appointments,
        &patients,
        &doctors,
        new_appointment,
    );

    assert_eq!(result, Err(HospitalError::SlotAlreadyBooked));
}

#[test]
fn test_reschedule_appointment() {
    let mut appointments = vec![
        create_appointment(1, "2026-12-15", "10:00"),
    ];

    let result = reschedule_appointment_record(
        &mut appointments,
        1,
        "2026-12-16".to_string(),
        "11:00".to_string(),
    );

    assert!(result.is_ok());
    assert_eq!(appointments[0].appointment_date, "2026-12-16");
    assert_eq!(appointments[0].appointment_time, "11:00");
}

#[test]
fn test_cancel_scheduled_appointment() {
    let mut appointments = vec![
        create_appointment(1, "2026-12-15", "10:00"),
    ];

    let result = cancel_appointment_record(&mut appointments, 1);

    assert!(result.is_ok());
    assert_eq!(
        appointments[0].status,
        AppointmentStatus::Cancelled
    );
}

#[test]
fn test_complete_cancelled_appointment() {
    let mut appointment = create_appointment(1, "2026-12-15", "10:00");
    appointment.status = AppointmentStatus::Cancelled;

    let mut appointments = vec![appointment];

    let result = complete_appointment_record(&mut appointments, 1);

    assert_eq!(result, Err(HospitalError::InvalidAppointment));
}

#[test]
fn test_complete_scheduled_appointment() {
    let mut appointments = vec![
        create_appointment(1, "2026-12-15", "10:00"),
    ];

    let result = complete_appointment_record(&mut appointments, 1);

    assert!(result.is_ok());
    assert_eq!(
        appointments[0].status,
        AppointmentStatus::Completed
    );
}

#[test]
fn test_book_slot_after_cancellation() {
    let patients = vec![create_patient()];
    let doctors = vec![create_doctor()];

    let mut first = create_appointment(1, "2026-12-15", "10:00");
    first.status = AppointmentStatus::Cancelled;

    let mut appointments = vec![first];

    let new_appointment = create_appointment(2, "2026-12-15", "10:00");

    let result = book_appointment_record(
        &mut appointments,
        &patients,
        &doctors,
        new_appointment,
    );

    assert!(result.is_ok());
    assert_eq!(appointments.len(), 2);
}

#[test]
fn test_cancel_completed_appointment() {
    let mut appointment = create_appointment(1, "2026-12-15", "10:00");
    appointment.status = AppointmentStatus::Completed;

    let mut appointments = vec![appointment];

    let result = cancel_appointment_record(&mut appointments, 1);

    assert_eq!(result, Err(HospitalError::InvalidAppointment));
}

#[test]
fn test_book_with_invalid_patient_id() {
    let patients = vec![create_patient()];
    let doctors = vec![create_doctor()];
    let mut appointments = Vec::new();

    let mut appointment = create_appointment(1, "2026-12-15", "10:00");
    appointment.patient_id = 999;

    let result = book_appointment_record(
        &mut appointments,
        &patients,
        &doctors,
        appointment,
    );

    assert_eq!(result, Err(HospitalError::PatientNotFound));
}

#[test]
fn test_book_with_invalid_doctor_id() {
    let patients = vec![create_patient()];
    let doctors = vec![create_doctor()];
    let mut appointments = Vec::new();

    let mut appointment = create_appointment(1, "2026-12-15", "10:00");
    appointment.doctor_id = 999;

    let result = book_appointment_record(
        &mut appointments,
        &patients,
        &doctors,
        appointment,
    );

    assert_eq!(result, Err(HospitalError::DoctorNotFound));
}
