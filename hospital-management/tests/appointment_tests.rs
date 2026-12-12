use hospital_management::errors::HospitalError;
use hospital_management::models::{Appointment, AppointmentStatus, Doctor, Gender, Patient};
use hospital_management::services::{appointment_service, doctor_service, patient_service};
use hospital_management::storage::HospitalStorage;

fn setup_storage() -> HospitalStorage {
    let mut storage = HospitalStorage::new();

    patient_service::register_patient(
        &mut storage,
        Patient::new(
            1,
            String::from("Alice"),
            30,
            String::from("555-1001"),
            Gender::Female,
        ),
    )
    .unwrap();
    patient_service::register_patient(
        &mut storage,
        Patient::new(
            2,
            String::from("Bob"),
            45,
            String::from("555-1002"),
            Gender::Male,
        ),
    )
    .unwrap();
    patient_service::deactivate_patient(&mut storage, 2).unwrap();

    doctor_service::add_doctor(
        &mut storage,
        Doctor::new(
            10,
            String::from("Dr. Carter"),
            String::from("Cardiology"),
            600.0,
            true,
        ),
    )
    .unwrap();
    doctor_service::add_doctor(
        &mut storage,
        Doctor::new(
            20,
            String::from("Dr. Adams"),
            String::from("Orthopedics"),
            450.0,
            false,
        ),
    )
    .unwrap();

    storage
}

#[test]
fn book_appointment_for_active_patient_and_available_doctor_succeeds() {
    let mut storage = setup_storage();
    let appt = Appointment::new(
        100,
        1,
        10,
        String::from("2026-12-15"),
        String::from("09:30"),
    );

    let res = appointment_service::book_appointment(&mut storage, appt);
    assert!(res.is_ok());
    assert_eq!(appointment_service::get_all_appointments(&storage).len(), 1);
}

#[test]
fn book_appointment_for_inactive_patient_returns_patient_inactive() {
    let mut storage = setup_storage();
    let appt = Appointment::new(
        101,
        2,
        10,
        String::from("2026-12-15"),
        String::from("10:00"),
    );

    let err = appointment_service::book_appointment(&mut storage, appt).unwrap_err();
    assert_eq!(err, HospitalError::PatientInactive);
}

#[test]
fn book_appointment_with_unavailable_doctor_returns_doctor_unavailable() {
    let mut storage = setup_storage();
    let appt = Appointment::new(
        102,
        1,
        20,
        String::from("2026-12-15"),
        String::from("11:00"),
    );

    let err = appointment_service::book_appointment(&mut storage, appt).unwrap_err();
    assert_eq!(err, HospitalError::DoctorUnavailable);
}

#[test]
fn book_already_occupied_doctor_slot_returns_slot_already_booked() {
    let mut storage = setup_storage();
    patient_service::register_patient(
        &mut storage,
        Patient::new(
            3,
            String::from("Clara"),
            27,
            String::from("555-1003"),
            Gender::Female,
        ),
    )
    .unwrap();

    appointment_service::book_appointment(
        &mut storage,
        Appointment::new(
            100,
            1,
            10,
            String::from("2026-12-15"),
            String::from("09:30"),
        ),
    )
    .unwrap();

    let conflict = Appointment::new(
        101,
        3,
        10,
        String::from("2026-12-15"),
        String::from("09:30"),
    );
    let err = appointment_service::book_appointment(&mut storage, conflict).unwrap_err();
    assert_eq!(err, HospitalError::SlotAlreadyBooked);
}

#[test]
fn reschedule_appointment_to_valid_available_slot_succeeds() {
    let mut storage = setup_storage();
    appointment_service::book_appointment(
        &mut storage,
        Appointment::new(
            100,
            1,
            10,
            String::from("2026-12-15"),
            String::from("09:30"),
        ),
    )
    .unwrap();

    appointment_service::reschedule_appointment(
        &mut storage,
        100,
        String::from("2026-12-16"),
        String::from("14:00"),
    )
    .unwrap();

    let updated = appointment_service::search_appointment_by_id(&storage, 100).unwrap();
    assert_eq!(updated.appointment_date, "2026-12-16");
    assert_eq!(updated.appointment_time, "14:00");
}

#[test]
fn cancel_scheduled_appointment_sets_status_cancelled_and_releases_slot() {
    let mut storage = setup_storage();
    patient_service::register_patient(
        &mut storage,
        Patient::new(
            3,
            String::from("Clara"),
            27,
            String::from("555-1003"),
            Gender::Female,
        ),
    )
    .unwrap();

    appointment_service::book_appointment(
        &mut storage,
        Appointment::new(
            100,
            1,
            10,
            String::from("2026-12-15"),
            String::from("09:30"),
        ),
    )
    .unwrap();

    appointment_service::cancel_appointment(&mut storage, 100).unwrap();
    let cancelled = appointment_service::search_appointment_by_id(&storage, 100).unwrap();
    assert_eq!(cancelled.status, AppointmentStatus::Cancelled);

    let rebook = Appointment::new(
        101,
        3,
        10,
        String::from("2026-12-15"),
        String::from("09:30"),
    );
    assert!(appointment_service::book_appointment(&mut storage, rebook).is_ok());
}

#[test]
fn attempt_to_complete_cancelled_appointment_returns_invalid_appointment() {
    let mut storage = setup_storage();
    appointment_service::book_appointment(
        &mut storage,
        Appointment::new(
            100,
            1,
            10,
            String::from("2026-12-15"),
            String::from("09:30"),
        ),
    )
    .unwrap();
    appointment_service::cancel_appointment(&mut storage, 100).unwrap();

    let err = appointment_service::complete_appointment(&mut storage, 100).unwrap_err();
    assert_eq!(err, HospitalError::InvalidAppointment);
}

#[test]
fn completed_appointment_cannot_be_cancelled() {
    let mut storage = setup_storage();
    appointment_service::book_appointment(
        &mut storage,
        Appointment::new(
            100,
            1,
            10,
            String::from("2026-12-15"),
            String::from("09:30"),
        ),
    )
    .unwrap();
    appointment_service::complete_appointment(&mut storage, 100).unwrap();

    let completed = appointment_service::search_appointment_by_id(&storage, 100).unwrap();
    assert_eq!(completed.status, AppointmentStatus::Completed);

    let err = appointment_service::cancel_appointment(&mut storage, 100).unwrap_err();
    assert_eq!(err, HospitalError::InvalidAppointment);
}

#[test]
fn booking_rejects_duplicate_id_and_missing_references() {
    let mut storage = setup_storage();
    appointment_service::book_appointment(
        &mut storage,
        Appointment::new(
            100,
            1,
            10,
            String::from("2026-12-15"),
            String::from("09:30"),
        ),
    )
    .unwrap();

    let dup_err = appointment_service::book_appointment(
        &mut storage,
        Appointment::new(
            100,
            1,
            10,
            String::from("2026-12-15"),
            String::from("10:30"),
        ),
    )
    .unwrap_err();
    assert!(matches!(dup_err, HospitalError::DuplicateId(_)));

    let missing_patient = appointment_service::book_appointment(
        &mut storage,
        Appointment::new(
            101,
            999,
            10,
            String::from("2026-12-15"),
            String::from("11:30"),
        ),
    )
    .unwrap_err();
    assert_eq!(missing_patient, HospitalError::PatientNotFound);

    let missing_doctor = appointment_service::book_appointment(
        &mut storage,
        Appointment::new(
            102,
            1,
            999,
            String::from("2026-12-15"),
            String::from("11:30"),
        ),
    )
    .unwrap_err();
    assert_eq!(missing_doctor, HospitalError::DoctorNotFound);
}

#[test]
fn reports_and_revenue_calculations_work_correctly() {
    let mut storage = setup_storage();
    doctor_service::change_doctor_availability(&mut storage, 20, true).unwrap();

    appointment_service::book_appointment(
        &mut storage,
        Appointment::new(
            100,
            1,
            10,
            String::from("2026-12-15"),
            String::from("09:00"),
        ),
    )
    .unwrap();
    appointment_service::book_appointment(
        &mut storage,
        Appointment::new(
            101,
            1,
            20,
            String::from("2026-12-15"),
            String::from("10:00"),
        ),
    )
    .unwrap();
    appointment_service::book_appointment(
        &mut storage,
        Appointment::new(
            102,
            1,
            10,
            String::from("2026-12-16"),
            String::from("11:00"),
        ),
    )
    .unwrap();

    appointment_service::complete_appointment(&mut storage, 100).unwrap();
    appointment_service::complete_appointment(&mut storage, 101).unwrap();
    appointment_service::cancel_appointment(&mut storage, 102).unwrap();

    assert_eq!(
        appointment_service::count_completed_appointments(&storage),
        2
    );
    assert_eq!(
        appointment_service::get_cancelled_appointments(&storage).len(),
        1
    );
    assert_eq!(
        appointment_service::get_completed_and_cancelled_appointments(&storage).len(),
        3
    );

    let total_revenue = appointment_service::calculate_total_completed_revenue(&storage);
    assert!((total_revenue - 1050.0).abs() < f64::EPSILON);

    let daily = appointment_service::get_daily_appointment_report(&storage, "2026-12-15");
    assert_eq!(daily.len(), 2);

    let stats = appointment_service::get_doctor_appointment_stats(&storage);
    assert_eq!(stats.len(), 2);
    assert_eq!(stats[0].completed_count, 1);
    assert_eq!(stats[0].cancelled_count, 1);
    assert!((stats[0].completed_revenue - 600.0).abs() < f64::EPSILON);
}
