use hospital_management::errors::HospitalError;
use hospital_management::models::{Appointment, AppointmentStatus, Doctor, Gender, Patient};
use hospital_management::services::{AppointmentService, DoctorService, PatientService};
use hospital_management::storage::HospitalStorage;

fn setup_storage() -> HospitalStorage {
    let mut storage = HospitalStorage::new();
    PatientService::register_patient(
        &mut storage,
        Patient::new(1, "Aarav".to_string(), 30, "9876543210".to_string(), Gender::Male),
    )
    .unwrap();
    PatientService::register_patient(
        &mut storage,
        Patient::new(2, "Meera".to_string(), 25, "9876501234".to_string(), Gender::Female),
    )
    .unwrap();
    DoctorService::add_doctor(
        &mut storage,
        Doctor::new(101, "Vikram Rao".to_string(), "Cardiology".to_string(), 800.0, true),
    )
    .unwrap();
    DoctorService::add_doctor(
        &mut storage,
        Doctor::new(102, "Ananya Iyer".to_string(), "Dermatology".to_string(), 600.0, false),
    )
    .unwrap();
    storage
}

#[test]
fn book_appointment_for_active_patient_and_available_doctor_succeeds() {
    let mut storage = setup_storage();
    let appt = Appointment::new(1001, 1, 101, "2026-12-15".to_string(), "10:00".to_string());
    let result = AppointmentService::book_appointment(&mut storage, appt);
    assert!(result.is_ok());
    assert_eq!(
        AppointmentService::find_appointment_by_id(&storage, 1001)
            .unwrap()
            .status,
        AppointmentStatus::Scheduled
    );
}

#[test]
fn book_appointment_for_inactive_patient_returns_patient_inactive() {
    let mut storage = setup_storage();
    PatientService::deactivate_patient(&mut storage, 1).unwrap();
    let appt = Appointment::new(1001, 1, 101, "2026-12-15".to_string(), "10:00".to_string());
    let result = AppointmentService::book_appointment(&mut storage, appt);
    assert_eq!(result, Err(HospitalError::PatientInactive));
}

#[test]
fn book_appointment_with_unavailable_doctor_returns_doctor_unavailable() {
    let mut storage = setup_storage();
    let appt = Appointment::new(1001, 1, 102, "2026-12-15".to_string(), "10:00".to_string());
    let result = AppointmentService::book_appointment(&mut storage, appt);
    assert_eq!(result, Err(HospitalError::DoctorUnavailable));
}

#[test]
fn book_already_occupied_doctor_slot_returns_slot_already_booked() {
    let mut storage = setup_storage();
    let a1 = Appointment::new(1001, 1, 101, "2026-12-15".to_string(), "10:00".to_string());
    let a2 = Appointment::new(1002, 2, 101, "2026-12-15".to_string(), "10:00".to_string());
    AppointmentService::book_appointment(&mut storage, a1).unwrap();
    let result = AppointmentService::book_appointment(&mut storage, a2);
    assert_eq!(result, Err(HospitalError::SlotAlreadyBooked));
}

#[test]
fn reschedule_appointment_to_available_slot_succeeds() {
    let mut storage = setup_storage();
    let a1 = Appointment::new(1001, 1, 101, "2026-12-15".to_string(), "10:00".to_string());
    AppointmentService::book_appointment(&mut storage, a1).unwrap();

    AppointmentService::reschedule_appointment(
        &mut storage,
        1001,
        "2026-12-16".to_string(),
        "11:30".to_string(),
    )
    .unwrap();

    let updated = AppointmentService::find_appointment_by_id(&storage, 1001).unwrap();
    assert_eq!(updated.appointment_date, "2026-12-16");
    assert_eq!(updated.appointment_time, "11:30");
}

#[test]
fn cancel_scheduled_appointment_sets_status_cancelled() {
    let mut storage = setup_storage();
    let a1 = Appointment::new(1001, 1, 101, "2026-12-15".to_string(), "10:00".to_string());
    AppointmentService::book_appointment(&mut storage, a1).unwrap();
    AppointmentService::cancel_appointment(&mut storage, 1001).unwrap();

    let appt = AppointmentService::find_appointment_by_id(&storage, 1001).unwrap();
    assert_eq!(appt.status, AppointmentStatus::Cancelled);
}

#[test]
fn attempt_to_complete_cancelled_appointment_returns_invalid_appointment() {
    let mut storage = setup_storage();
    let a1 = Appointment::new(1001, 1, 101, "2026-12-15".to_string(), "10:00".to_string());
    AppointmentService::book_appointment(&mut storage, a1).unwrap();
    AppointmentService::cancel_appointment(&mut storage, 1001).unwrap();

    let result = AppointmentService::complete_appointment(&mut storage, 1001);
    assert_eq!(result, Err(HospitalError::InvalidAppointment));
}

#[test]
fn booking_slot_after_cancellation_succeeds() {
    let mut storage = setup_storage();
    let a1 = Appointment::new(1001, 1, 101, "2026-12-15".to_string(), "10:00".to_string());
    AppointmentService::book_appointment(&mut storage, a1).unwrap();
    AppointmentService::cancel_appointment(&mut storage, 1001).unwrap();

    let a2 = Appointment::new(1002, 2, 101, "2026-12-15".to_string(), "10:00".to_string());
    let result = AppointmentService::book_appointment(&mut storage, a2);
    assert!(result.is_ok());
}

#[test]
fn complete_appointment_and_reject_cancellation_of_completed() {
    let mut storage = setup_storage();
    let a1 = Appointment::new(1001, 1, 101, "2026-12-15".to_string(), "10:00".to_string());
    AppointmentService::book_appointment(&mut storage, a1).unwrap();
    AppointmentService::complete_appointment(&mut storage, 1001).unwrap();

    assert_eq!(
        AppointmentService::find_appointment_by_id(&storage, 1001)
            .unwrap()
            .status,
        AppointmentStatus::Completed
    );
    let cancel_result = AppointmentService::cancel_appointment(&mut storage, 1001);
    assert_eq!(cancel_result, Err(HospitalError::InvalidAppointment));
}

#[test]
fn duplicate_appointment_id_and_invalid_references_return_errors() {
    let mut storage = setup_storage();
    let a1 = Appointment::new(1001, 1, 101, "2026-12-15".to_string(), "10:00".to_string());
    AppointmentService::book_appointment(&mut storage, a1).unwrap();

    let dup = Appointment::new(1001, 2, 101, "2026-12-15".to_string(), "11:00".to_string());
    assert!(matches!(
        AppointmentService::book_appointment(&mut storage, dup),
        Err(HospitalError::DuplicateId(_))
    ));

    let bad_patient = Appointment::new(1002, 999, 101, "2026-12-15".to_string(), "11:00".to_string());
    assert_eq!(
        AppointmentService::book_appointment(&mut storage, bad_patient),
        Err(HospitalError::PatientNotFound)
    );

    let bad_doctor = Appointment::new(1003, 1, 999, "2026-12-15".to_string(), "11:00".to_string());
    assert_eq!(
        AppointmentService::book_appointment(&mut storage, bad_doctor),
        Err(HospitalError::DoctorNotFound)
    );
}

#[test]
fn reporting_revenue_history_and_doctor_stats() {
    let mut storage = setup_storage();
    DoctorService::change_doctor_availability(&mut storage, 102, true).unwrap();

    let a1 = Appointment::new(1001, 1, 101, "2026-12-15".to_string(), "10:00".to_string());
    let a2 = Appointment::new(1002, 2, 101, "2026-12-15".to_string(), "11:00".to_string());
    let a3 = Appointment::new(1003, 1, 102, "2026-12-15".to_string(), "09:00".to_string());
    AppointmentService::book_appointment(&mut storage, a1).unwrap();
    AppointmentService::book_appointment(&mut storage, a2).unwrap();
    AppointmentService::book_appointment(&mut storage, a3).unwrap();

    AppointmentService::complete_appointment(&mut storage, 1001).unwrap();
    AppointmentService::cancel_appointment(&mut storage, 1002).unwrap();
    AppointmentService::complete_appointment(&mut storage, 1003).unwrap();

    assert_eq!(AppointmentService::completed_appointment_count(&storage), 2);
    assert_eq!(AppointmentService::cancelled_appointments(&storage).len(), 1);
    assert_eq!(
        AppointmentService::completed_and_cancelled_appointments(&storage).len(),
        3
    );
    assert_eq!(AppointmentService::total_completed_revenue(&storage), 1400.0);
    assert_eq!(
        AppointmentService::daily_appointment_report(&storage, "2026-12-15").len(),
        3
    );

    let history = AppointmentService::patient_appointment_history(&storage, 1).unwrap();
    assert_eq!(history.len(), 2);
    assert_eq!(history[0].appointment_id, 1003);
    assert_eq!(history[1].appointment_id, 1001);

    let stats = AppointmentService::doctor_wise_statistics(&storage);
    assert_eq!(stats.len(), 2);
    assert_eq!(stats[0].completed_count, 1);
    assert_eq!(stats[0].cancelled_count, 1);
    assert_eq!(stats[0].completed_revenue, 800.0);
}
