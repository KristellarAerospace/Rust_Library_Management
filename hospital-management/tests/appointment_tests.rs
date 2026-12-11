use hospital_management::errors::HospitalError;
use hospital_management::models::{Appointment, AppointmentStatus, Doctor, Gender, Patient};
use hospital_management::services::{
    AppointmentService, DoctorService, PatientService, ReportService,
};
use hospital_management::storage::HospitalStorage;
use hospital_management::traits::DisplayInfo;

fn setup_storage() -> HospitalStorage {
    let mut storage = HospitalStorage::new();

    PatientService::register_patient(
        &mut storage,
        Patient::new(101, "Alice Johnson", 32, "555-0101", Gender::Female),
    )
    .unwrap();
    PatientService::register_patient(
        &mut storage,
        Patient::new(102, "Bob Smith", 45, "555-0102", Gender::Male),
    )
    .unwrap();
    PatientService::deactivate_patient(&mut storage, 102).unwrap();

    DoctorService::add_doctor(
        &mut storage,
        Doctor::new(201, "Dr. Priya Nair", "Cardiology", 150.0, true),
    )
    .unwrap();
    DoctorService::add_doctor(
        &mut storage,
        Doctor::new(202, "Dr. Mark Chen", "Neurology", 220.0, false),
    )
    .unwrap();
    DoctorService::add_doctor(
        &mut storage,
        Doctor::new(203, "Dr. Elena Gomez", "Dermatology", 120.0, true),
    )
    .unwrap();

    storage
}

#[test]
fn book_appointment_successfully() {
    let mut storage = setup_storage();
    let appt = Appointment::new(301, 101, 201, "2026-12-20", "10:00");

    let booked =
        AppointmentService::book_appointment(&mut storage, appt).expect("booking should succeed");

    assert_eq!(booked.appointment_id, 301);
    assert_eq!(booked.status, AppointmentStatus::Scheduled);
    assert!(booked.display_info().contains("2026-12-20"));
    assert_eq!(
        AppointmentService::find_appointment_by_id(&storage, 301)
            .unwrap()
            .doctor_id,
        201
    );
}

#[test]
fn reject_duplicate_appointment_id() {
    let mut storage = setup_storage();
    AppointmentService::book_appointment(
        &mut storage,
        Appointment::new(301, 101, 201, "2026-12-20", "10:00"),
    )
    .unwrap();

    let result = AppointmentService::book_appointment(
        &mut storage,
        Appointment::new(301, 101, 203, "2026-12-21", "11:00"),
    );

    assert_eq!(result, Err(HospitalError::DuplicateAppointmentId(301)));
    assert_eq!(AppointmentService::get_all_appointments(&storage).len(), 1);
}

#[test]
fn reject_invalid_patient_and_doctor_references() {
    let mut storage = setup_storage();

    let missing_patient = AppointmentService::book_appointment(
        &mut storage,
        Appointment::new(301, 999, 201, "2026-12-20", "10:00"),
    );
    assert_eq!(missing_patient, Err(HospitalError::PatientNotFound(999)));

    let missing_doctor = AppointmentService::book_appointment(
        &mut storage,
        Appointment::new(302, 101, 888, "2026-12-20", "10:00"),
    );
    assert_eq!(missing_doctor, Err(HospitalError::DoctorNotFound(888)));
    assert!(AppointmentService::get_all_appointments(&storage).is_empty());
}

#[test]
fn reject_inactive_patient_booking() {
    let mut storage = setup_storage();

    let result = AppointmentService::book_appointment(
        &mut storage,
        Appointment::new(301, 102, 201, "2026-12-20", "10:00"),
    );

    assert_eq!(result, Err(HospitalError::PatientInactive(102)));
    assert!(AppointmentService::get_all_appointments(&storage).is_empty());
}

#[test]
fn reject_unavailable_doctor_booking() {
    let mut storage = setup_storage();

    let result = AppointmentService::book_appointment(
        &mut storage,
        Appointment::new(301, 101, 202, "2026-12-20", "10:00"),
    );

    assert_eq!(result, Err(HospitalError::DoctorUnavailable(202)));
    assert!(AppointmentService::get_all_appointments(&storage).is_empty());
}

#[test]
fn reject_occupied_doctor_time_slot() {
    let mut storage = setup_storage();
    PatientService::register_patient(
        &mut storage,
        Patient::new(103, "Carol Davis", 28, "555-0103", Gender::Female),
    )
    .unwrap();

    AppointmentService::book_appointment(
        &mut storage,
        Appointment::new(301, 101, 201, "2026-12-20", "10:00"),
    )
    .unwrap();

    let conflict = AppointmentService::book_appointment(
        &mut storage,
        Appointment::new(302, 103, 201, "2026-12-20", "10:00"),
    );

    assert_eq!(
        conflict,
        Err(HospitalError::SlotAlreadyBooked {
            doctor_id: 201,
            date: "2026-12-20".to_string(),
            time: "10:00".to_string(),
        })
    );
    assert_eq!(AppointmentService::get_all_appointments(&storage).len(), 1);
}

#[test]
fn reschedule_appointment_successfully_and_reject_conflicting_reschedule() {
    let mut storage = setup_storage();
    AppointmentService::book_appointment(
        &mut storage,
        Appointment::new(301, 101, 201, "2026-12-20", "10:00"),
    )
    .unwrap();
    AppointmentService::book_appointment(
        &mut storage,
        Appointment::new(302, 101, 201, "2026-12-20", "11:00"),
    )
    .unwrap();

    // Conflicting reschedule must fail without modifying appointment 301.
    let conflict =
        AppointmentService::reschedule_appointment(&mut storage, 301, "2026-12-20", "11:00");
    assert_eq!(
        conflict,
        Err(HospitalError::SlotAlreadyBooked {
            doctor_id: 201,
            date: "2026-12-20".to_string(),
            time: "11:00".to_string(),
        })
    );
    let unchanged = AppointmentService::find_appointment_by_id(&storage, 301).unwrap();
    assert_eq!(unchanged.appointment_time, "10:00");

    // Valid reschedule to an open slot succeeds and releases the previous slot.
    let rescheduled =
        AppointmentService::reschedule_appointment(&mut storage, 301, "2026-12-20", "14:30")
            .unwrap();
    assert_eq!(rescheduled.appointment_date, "2026-12-20");
    assert_eq!(rescheduled.appointment_time, "14:30");

    // Old slot 10:00 is now free for a new booking.
    AppointmentService::book_appointment(
        &mut storage,
        Appointment::new(303, 101, 201, "2026-12-20", "10:00"),
    )
    .expect("released slot should be bookable");
}

#[test]
fn cancel_scheduled_appointment_and_rebook_released_slot() {
    let mut storage = setup_storage();
    AppointmentService::book_appointment(
        &mut storage,
        Appointment::new(301, 101, 201, "2026-12-20", "10:00"),
    )
    .unwrap();

    let cancelled = AppointmentService::cancel_appointment(&mut storage, 301).unwrap();
    assert_eq!(cancelled.status, AppointmentStatus::Cancelled);

    // Booking the released slot succeeds.
    let rebooked = AppointmentService::book_appointment(
        &mut storage,
        Appointment::new(302, 101, 201, "2026-12-20", "10:00"),
    )
    .expect("cancelled appointment must release the doctor's slot");
    assert_eq!(rebooked.appointment_id, 302);
}

#[test]
fn complete_appointment_and_reject_invalid_state_transitions() {
    let mut storage = setup_storage();
    AppointmentService::book_appointment(
        &mut storage,
        Appointment::new(301, 101, 201, "2026-12-20", "10:00"),
    )
    .unwrap();
    AppointmentService::book_appointment(
        &mut storage,
        Appointment::new(302, 101, 201, "2026-12-20", "11:00"),
    )
    .unwrap();

    // Complete 301 -> cannot be cancelled or completed again or rescheduled.
    let completed = AppointmentService::complete_appointment(&mut storage, 301).unwrap();
    assert_eq!(completed.status, AppointmentStatus::Completed);
    assert!(matches!(
        AppointmentService::cancel_appointment(&mut storage, 301),
        Err(HospitalError::InvalidAppointment(_))
    ));
    assert!(matches!(
        AppointmentService::complete_appointment(&mut storage, 301),
        Err(HospitalError::InvalidAppointment(_))
    ));
    assert!(matches!(
        AppointmentService::reschedule_appointment(&mut storage, 301, "2026-12-21", "10:00"),
        Err(HospitalError::InvalidAppointment(_))
    ));

    // Cancel 302 -> cannot be completed or cancelled again or rescheduled.
    AppointmentService::cancel_appointment(&mut storage, 302).unwrap();
    assert!(matches!(
        AppointmentService::complete_appointment(&mut storage, 302),
        Err(HospitalError::InvalidAppointment(_))
    ));
    assert!(matches!(
        AppointmentService::cancel_appointment(&mut storage, 302),
        Err(HospitalError::InvalidAppointment(_))
    ));
    assert!(matches!(
        AppointmentService::reschedule_appointment(&mut storage, 302, "2026-12-21", "11:00"),
        Err(HospitalError::InvalidAppointment(_))
    ));
}

#[test]
fn completed_appointment_continues_to_occupy_historical_slot() {
    let mut storage = setup_storage();
    AppointmentService::book_appointment(
        &mut storage,
        Appointment::new(301, 101, 201, "2026-12-20", "10:00"),
    )
    .unwrap();
    AppointmentService::complete_appointment(&mut storage, 301).unwrap();

    let conflict = AppointmentService::book_appointment(
        &mut storage,
        Appointment::new(302, 101, 201, "2026-12-20", "10:00"),
    );
    assert!(matches!(
        conflict,
        Err(HospitalError::SlotAlreadyBooked { .. })
    ));
}

#[test]
fn invalid_date_and_time_formats_are_rejected() {
    let mut storage = setup_storage();

    // Feb 30 is invalid.
    let bad_date = AppointmentService::book_appointment(
        &mut storage,
        Appointment::new(301, 101, 201, "2026-02-30", "10:00"),
    );
    assert!(matches!(bad_date, Err(HospitalError::InvalidInput(_))));

    // 25:00 is invalid.
    let bad_time = AppointmentService::book_appointment(
        &mut storage,
        Appointment::new(302, 101, 201, "2026-12-20", "25:00"),
    );
    assert!(matches!(bad_time, Err(HospitalError::InvalidInput(_))));
    assert!(AppointmentService::get_all_appointments(&storage).is_empty());
}

#[test]
fn revenue_calculation_and_reports_work_accurately() {
    let mut storage = setup_storage();

    // Doctor 201 fee = 150.0, Doctor 203 fee = 120.0.
    AppointmentService::book_appointment(
        &mut storage,
        Appointment::new(301, 101, 201, "2026-12-20", "09:00"),
    )
    .unwrap();
    AppointmentService::book_appointment(
        &mut storage,
        Appointment::new(302, 101, 203, "2026-12-20", "10:30"),
    )
    .unwrap();
    AppointmentService::book_appointment(
        &mut storage,
        Appointment::new(303, 101, 201, "2026-12-20", "14:00"),
    )
    .unwrap();
    AppointmentService::book_appointment(
        &mut storage,
        Appointment::new(304, 101, 203, "2026-12-21", "11:00"),
    )
    .unwrap();

    // Complete 301 ($150) and 302 ($120); cancel 303; keep 304 scheduled.
    AppointmentService::complete_appointment(&mut storage, 301).unwrap();
    AppointmentService::complete_appointment(&mut storage, 302).unwrap();
    AppointmentService::cancel_appointment(&mut storage, 303).unwrap();

    assert_eq!(ReportService::completed_appointments(&storage).len(), 2);
    assert_eq!(ReportService::completed_appointments_count(&storage), 2);
    assert_eq!(ReportService::cancelled_appointments(&storage).len(), 1);

    let cancelled_summaries = ReportService::cancelled_appointment_summaries(&storage);
    assert_eq!(cancelled_summaries.len(), 1);
    assert!(cancelled_summaries[0].contains("Alice Johnson"));
    assert!(cancelled_summaries[0].contains("Dr. Priya Nair"));

    // Total revenue = 150.0 + 120.0 = 270.0 (cancelled and scheduled appointments excluded).
    let revenue = ReportService::total_completed_revenue(&storage);
    assert!((revenue - 270.0).abs() < f64::EPSILON);

    // Appointment fee lookup uses Calculable on the doctor.
    let single_fee = AppointmentService::calculate_appointment_fee(&storage, 301).unwrap();
    assert!((single_fee - 150.0).abs() < f64::EPSILON);

    // Daily report for 2026-12-20 should include 301, 302, 303 sorted by time.
    let daily = ReportService::daily_appointment_report(&storage, "2026-12-20").unwrap();
    assert_eq!(daily.len(), 3);
    assert_eq!(daily[0].appointment_id, 301);
    assert_eq!(daily[1].appointment_id, 302);
    assert_eq!(daily[2].appointment_id, 303);

    // Doctor-wise statistics.
    let stats = ReportService::doctor_wise_statistics(&storage);
    assert_eq!(stats.len(), 3);
    let doc201_stats = stats.iter().find(|s| s.doctor_id == 201).unwrap();
    assert_eq!(doc201_stats.total_appointments, 2);
    assert_eq!(doc201_stats.completed_count, 1);
    assert_eq!(doc201_stats.cancelled_count, 1);
    assert!((doc201_stats.completed_revenue - 150.0).abs() < f64::EPSILON);

    // Grouped doctors and active patients reports.
    let grouped = ReportService::doctors_grouped_by_specialization(&storage);
    assert_eq!(grouped.len(), 3);
    assert_eq!(ReportService::active_patients(&storage).len(), 1);
}

#[test]
fn patient_and_doctor_appointment_history_sorted_chronologically() {
    let mut storage = setup_storage();
    AppointmentService::book_appointment(
        &mut storage,
        Appointment::new(302, 101, 201, "2026-12-22", "15:00"),
    )
    .unwrap();
    AppointmentService::book_appointment(
        &mut storage,
        Appointment::new(301, 101, 201, "2026-12-20", "09:00"),
    )
    .unwrap();

    let patient_history = AppointmentService::get_patient_history(&storage, 101).unwrap();
    assert_eq!(patient_history.len(), 2);
    assert_eq!(patient_history[0].appointment_id, 301);
    assert_eq!(patient_history[1].appointment_id, 302);

    let doctor_history = AppointmentService::get_doctor_history(&storage, 201).unwrap();
    assert_eq!(doctor_history.len(), 2);
    assert_eq!(doctor_history[0].appointment_id, 301);

    assert_eq!(
        AppointmentService::get_patient_history(&storage, 999),
        Err(HospitalError::PatientNotFound(999))
    );
    assert_eq!(
        AppointmentService::get_doctor_history(&storage, 999),
        Err(HospitalError::DoctorNotFound(999))
    );
}
