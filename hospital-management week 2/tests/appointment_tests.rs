use std::fs;

use hospital_management::{
    Appointment, AppointmentService, AppointmentStatus, BillableAppointment, Calculable, Doctor,
    DoctorService, Gender, HospitalError, HospitalStorage, Patient, PatientService,
};

fn setup_services() -> (PatientService, DoctorService, AppointmentService) {
    let mut patients = PatientService::new();
    patients
        .register_patient(Patient::new(
            1,
            "Alice Johnson".to_string(),
            30,
            "555-0101".to_string(),
            Gender::Female,
        ))
        .unwrap();
    patients
        .register_patient(Patient::new(
            2,
            "Bob Smith".to_string(),
            45,
            "555-0102".to_string(),
            Gender::Male,
        ))
        .unwrap();
    patients.deactivate_patient(2).unwrap();

    let mut doctors = DoctorService::new();
    doctors
        .add_doctor(Doctor::new(
            101,
            "Dr. Elena Vance".to_string(),
            "Cardiology".to_string(),
            120.0,
            true,
        ))
        .unwrap();
    doctors
        .add_doctor(Doctor::new(
            102,
            "Dr. Raj Kapoor".to_string(),
            "Orthopedics".to_string(),
            100.0,
            false,
        ))
        .unwrap();

    (patients, doctors, AppointmentService::new())
}

#[test]
fn book_appointment_for_active_patient_and_available_doctor_succeeds() {
    let (patients, doctors, mut appts) = setup_services();
    let appt = Appointment::new(
        1001,
        1,
        101,
        "2026-12-20".to_string(),
        "09:30".to_string(),
    );

    assert!(appts.book_appointment(appt, &patients, &doctors).is_ok());
    let stored = appts.find_by_id(1001).unwrap();
    assert_eq!(stored.status, AppointmentStatus::Scheduled);
}

#[test]
fn book_appointment_for_inactive_patient_fails() {
    let (patients, doctors, mut appts) = setup_services();
    let appt = Appointment::new(
        1001,
        2,
        101,
        "2026-12-20".to_string(),
        "09:30".to_string(),
    );

    let err = appts
        .book_appointment(appt, &patients, &doctors)
        .unwrap_err();
    assert_eq!(err, HospitalError::PatientInactive);
}

#[test]
fn book_appointment_with_unavailable_doctor_fails() {
    let (patients, doctors, mut appts) = setup_services();
    let appt = Appointment::new(
        1001,
        1,
        102,
        "2026-12-20".to_string(),
        "09:30".to_string(),
    );

    let err = appts
        .book_appointment(appt, &patients, &doctors)
        .unwrap_err();
    assert_eq!(err, HospitalError::DoctorUnavailable);
}

#[test]
fn book_already_occupied_doctor_slot_fails() {
    let (mut patients, doctors, mut appts) = setup_services();
    patients
        .register_patient(Patient::new(
            3,
            "Charlie Brown".to_string(),
            25,
            "555-0103".to_string(),
            Gender::Male,
        ))
        .unwrap();

    let first = Appointment::new(
        1001,
        1,
        101,
        "2026-12-20".to_string(),
        "10:00".to_string(),
    );
    let second = Appointment::new(
        1002,
        3,
        101,
        "2026-12-20".to_string(),
        "10:00".to_string(),
    );

    appts.book_appointment(first, &patients, &doctors).unwrap();
    let err = appts
        .book_appointment(second, &patients, &doctors)
        .unwrap_err();
    assert_eq!(err, HospitalError::SlotAlreadyBooked);
}

#[test]
fn reschedule_appointment_to_valid_slot_succeeds() {
    let (patients, doctors, mut appts) = setup_services();
    let appt = Appointment::new(
        1001,
        1,
        101,
        "2026-12-20".to_string(),
        "10:00".to_string(),
    );
    appts.book_appointment(appt, &patients, &doctors).unwrap();

    appts
        .reschedule_appointment(
            1001,
            "2026-12-21".to_string(),
            "14:30".to_string(),
            &doctors,
        )
        .unwrap();

    let updated = appts.find_by_id(1001).unwrap();
    assert_eq!(updated.appointment_date, "2026-12-21");
    assert_eq!(updated.appointment_time, "14:30");
}

#[test]
fn cancel_scheduled_appointment_sets_status_cancelled_and_releases_slot() {
    let (mut patients, doctors, mut appts) = setup_services();
    patients
        .register_patient(Patient::new(
            3,
            "Charlie Brown".to_string(),
            25,
            "555-0103".to_string(),
            Gender::Male,
        ))
        .unwrap();

    let first = Appointment::new(
        1001,
        1,
        101,
        "2026-12-20".to_string(),
        "10:00".to_string(),
    );
    appts.book_appointment(first, &patients, &doctors).unwrap();
    appts.cancel_appointment(1001).unwrap();

    assert_eq!(
        appts.find_by_id(1001).unwrap().status,
        AppointmentStatus::Cancelled
    );

    // Rebooking the released slot succeeds
    let replacement = Appointment::new(
        1002,
        3,
        101,
        "2026-12-20".to_string(),
        "10:00".to_string(),
    );
    assert!(appts
        .book_appointment(replacement, &patients, &doctors)
        .is_ok());
}

#[test]
fn attempt_to_complete_cancelled_appointment_returns_invalid_appointment() {
    let (patients, doctors, mut appts) = setup_services();
    let appt = Appointment::new(
        1001,
        1,
        101,
        "2026-12-20".to_string(),
        "10:00".to_string(),
    );
    appts.book_appointment(appt, &patients, &doctors).unwrap();
    appts.cancel_appointment(1001).unwrap();

    let err = appts.complete_appointment(1001).unwrap_err();
    assert_eq!(err, HospitalError::InvalidAppointment);
}

#[test]
fn complete_appointment_and_reject_cancellation_of_completed() {
    let (patients, doctors, mut appts) = setup_services();
    let appt = Appointment::new(
        1001,
        1,
        101,
        "2026-12-20".to_string(),
        "11:00".to_string(),
    );
    appts.book_appointment(appt, &patients, &doctors).unwrap();
    appts.complete_appointment(1001).unwrap();

    assert_eq!(
        appts.find_by_id(1001).unwrap().status,
        AppointmentStatus::Completed
    );

    let err = appts.cancel_appointment(1001).unwrap_err();
    assert_eq!(err, HospitalError::InvalidAppointment);
}

#[test]
fn duplicate_appointment_and_missing_references_return_errors() {
    let (patients, doctors, mut appts) = setup_services();
    let appt = Appointment::new(
        1001,
        1,
        101,
        "2026-12-20".to_string(),
        "09:00".to_string(),
    );
    appts.book_appointment(appt, &patients, &doctors).unwrap();

    let dup_id = Appointment::new(
        1001,
        1,
        101,
        "2026-12-21".to_string(),
        "09:00".to_string(),
    );
    assert_eq!(
        appts
            .book_appointment(dup_id, &patients, &doctors)
            .unwrap_err(),
        HospitalError::DuplicateAppointmentId(1001)
    );

    let bad_patient = Appointment::new(
        1002,
        999,
        101,
        "2026-12-21".to_string(),
        "09:00".to_string(),
    );
    assert_eq!(
        appts
            .book_appointment(bad_patient, &patients, &doctors)
            .unwrap_err(),
        HospitalError::PatientNotFound
    );

    let bad_doctor = Appointment::new(
        1003,
        1,
        999,
        "2026-12-21".to_string(),
        "09:00".to_string(),
    );
    assert_eq!(
        appts
            .book_appointment(bad_doctor, &patients, &doctors)
            .unwrap_err(),
        HospitalError::DoctorNotFound
    );
}

#[test]
fn reporting_revenue_history_and_json_persistence() {
    let mut storage = HospitalStorage::new();
    storage
        .patients
        .register_patient(Patient::new(
            1,
            "Alice Johnson".to_string(),
            30,
            "555-0101".to_string(),
            Gender::Female,
        ))
        .unwrap();
    storage
        .doctors
        .add_doctor(Doctor::new(
            101,
            "Dr. Elena Vance".to_string(),
            "Cardiology".to_string(),
            120.0,
            true,
        ))
        .unwrap();

    let a1 = Appointment::new(1, 1, 101, "2026-12-20".to_string(), "11:00".to_string());
    let a2 = Appointment::new(2, 1, 101, "2026-12-20".to_string(), "09:00".to_string());
    let a3 = Appointment::new(3, 1, 101, "2026-12-21".to_string(), "10:00".to_string());

    storage
        .appointments
        .book_appointment(a1, &storage.patients, &storage.doctors)
        .unwrap();
    storage
        .appointments
        .book_appointment(a2, &storage.patients, &storage.doctors)
        .unwrap();
    storage
        .appointments
        .book_appointment(a3, &storage.patients, &storage.doctors)
        .unwrap();

    storage.appointments.complete_appointment(1).unwrap();
    storage.appointments.complete_appointment(2).unwrap();
    storage.appointments.cancel_appointment(3).unwrap();

    // Revenue and reports
    assert_eq!(storage.appointments.count_completed_appointments(), 2);
    assert_eq!(storage.appointments.get_cancelled_appointments().len(), 1);
    assert_eq!(
        storage
            .appointments
            .calculate_total_revenue(&storage.doctors),
        240.0
    );
    assert_eq!(
        storage
            .appointments
            .daily_appointment_report("2026-12-20")
            .len(),
        2
    );

    // Chronological history (09:00 before 11:00)
    let history = storage.appointments.get_patient_history(1);
    assert_eq!(history.len(), 3);
    assert_eq!(history[0].appointment_id, 2);
    assert_eq!(history[1].appointment_id, 1);
    assert_eq!(history[2].appointment_id, 3);

    // BillableAppointment fee checks
    let doc = storage.doctors.find_by_id(101).unwrap();
    assert_eq!(
        BillableAppointment {
            appointment: history[2],
            doctor: doc
        }
        .calculate_fee(),
        0.0
    );

    // Doctor-wise stats
    let stats = storage
        .appointments
        .doctor_wise_statistics(&storage.doctors);
    assert_eq!(stats.len(), 1);
    assert_eq!(stats[0].completed_count, 2);
    assert_eq!(stats[0].cancelled_count, 1);
    assert_eq!(stats[0].total_revenue, 240.0);

    // JSON round-trip persistence
    let temp_path = std::env::temp_dir().join("hospital_management_test_roundtrip.json");
    storage.save_to_json(&temp_path).unwrap();
    let loaded = HospitalStorage::load_from_json(&temp_path).unwrap();
    let _ = fs::remove_file(&temp_path);

    assert_eq!(loaded.patients.get_all_patients().len(), 1);
    assert_eq!(loaded.doctors.get_all_doctors().len(), 1);
    assert_eq!(loaded.appointments.get_all_appointments().len(), 3);
}
