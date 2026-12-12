
use week2::errors::HospitalError;
use week2::models::{
    Appointment,
    AppointmentStatus,
    Doctor,
    Gender,
    Patient,
    PatientStatus,
};
use week2::services::{
    AppointmentService,
    DoctorService,
    PatientService,
};
use week2::storage::HospitalStorage;

// --------------------------------------------------
// TEST HELPER FUNCTIONS
// --------------------------------------------------

fn create_test_patient(id: u32, status: PatientStatus) -> Patient {
    Patient {
        patient_id: id,
        name: "Ananya".to_string(),
        age: 25,
        phone: "9876543210".to_string(),
        gender: Gender::Female,
        status,
    }
}

fn create_test_doctor(id: u32, availability: bool) -> Doctor {
    Doctor {
        doctor_id: id,
        name: "Dr. Sharma".to_string(),
        specialization: "Cardiology".to_string(),
        consultation_fee: 500.0,
        availability,
    }
}

fn create_test_appointment(id: u32) -> Appointment {
    Appointment {
        appointment_id: id,
        patient_id: 1,
        doctor_id: 1,
        appointment_date: "20-12-2026".to_string(),
        appointment_time: "10:30 AM".to_string(),
        status: AppointmentStatus::Scheduled,
    }
}

fn setup_hospital() -> HospitalStorage {
    let mut storage = HospitalStorage::default();

    PatientService::register_patient(
        &mut storage,
        create_test_patient(1, PatientStatus::Active),
    )
    .unwrap();

    DoctorService::add_doctor(
        &mut storage,
        create_test_doctor(1, true),
    )
    .unwrap();

    storage
}

// --------------------------------------------------
// TEST 1: BOOK A VALID APPOINTMENT
// --------------------------------------------------

#[test]
fn test_book_valid_appointment() {
    let mut storage = setup_hospital();

    let appointment = create_test_appointment(1);

    let result =
        AppointmentService::book_appointment(
            &mut storage,
            appointment,
        );

    assert!(result.is_ok());
    assert_eq!(storage.appointments.len(), 1);
}

// --------------------------------------------------
// TEST 2: REJECT DUPLICATE APPOINTMENT ID
// --------------------------------------------------

#[test]
fn test_book_duplicate_appointment_id() {
    let mut storage = setup_hospital();

    let appointment1 = create_test_appointment(1);
    let appointment2 = create_test_appointment(1);

    AppointmentService::book_appointment(
        &mut storage,
        appointment1,
    )
    .unwrap();

    let result =
        AppointmentService::book_appointment(
            &mut storage,
            appointment2,
        );

    assert_eq!(
        result,
        Err(HospitalError::DuplicateAppointmentId)
    );
}

// --------------------------------------------------
// TEST 3: REJECT APPOINTMENT FOR INACTIVE PATIENT
// --------------------------------------------------

#[test]
fn test_book_appointment_for_inactive_patient() {
    let mut storage = HospitalStorage::default();

    PatientService::register_patient(
        &mut storage,
        create_test_patient(1, PatientStatus::Inactive),
    )
    .unwrap();

    DoctorService::add_doctor(
        &mut storage,
        create_test_doctor(1, true),
    )
    .unwrap();

    let result =
        AppointmentService::book_appointment(
            &mut storage,
            create_test_appointment(1),
        );

    assert_eq!(result, Err(HospitalError::PatientInactive));
}

// --------------------------------------------------
// TEST 4: REJECT APPOINTMENT FOR UNAVAILABLE DOCTOR
// --------------------------------------------------

#[test]
fn test_book_appointment_with_unavailable_doctor() {
    let mut storage = HospitalStorage::default();

    PatientService::register_patient(
        &mut storage,
        create_test_patient(1, PatientStatus::Active),
    )
    .unwrap();

    DoctorService::add_doctor(
        &mut storage,
        create_test_doctor(1, false),
    )
    .unwrap();

    let result =
        AppointmentService::book_appointment(
            &mut storage,
            create_test_appointment(1),
        );

    assert_eq!(result, Err(HospitalError::DoctorUnavailable));
}

// --------------------------------------------------
// TEST 5: PREVENT DOUBLE BOOKING
// --------------------------------------------------

#[test]
fn test_prevent_double_booking() {
    let mut storage = setup_hospital();

    let appointment1 = create_test_appointment(1);
    let appointment2 = create_test_appointment(2);

    AppointmentService::book_appointment(
        &mut storage,
        appointment1,
    )
    .unwrap();

    let result =
        AppointmentService::book_appointment(
            &mut storage,
            appointment2,
        );

    assert_eq!(result, Err(HospitalError::SlotAlreadyBooked));
}

// --------------------------------------------------
// TEST 6: CANCEL AN APPOINTMENT
// --------------------------------------------------

#[test]
fn test_cancel_appointment() {
    let mut storage = setup_hospital();

    AppointmentService::book_appointment(
        &mut storage,
        create_test_appointment(1),
    )
    .unwrap();

    let result =
        AppointmentService::cancel_appointment(
            &mut storage,
            1,
        );

    assert!(result.is_ok());

    assert_eq!(
        storage.appointments[0].status,
        AppointmentStatus::Cancelled
    );
}

// --------------------------------------------------
// TEST 7: COMPLETE AN APPOINTMENT
// --------------------------------------------------

#[test]
fn test_complete_appointment() {
    let mut storage = setup_hospital();

    AppointmentService::book_appointment(
        &mut storage,
        create_test_appointment(1),
    )
    .unwrap();

    let result =
        AppointmentService::complete_appointment(
            &mut storage,
            1,
        );

    assert!(result.is_ok());

    assert_eq!(
        storage.appointments[0].status,
        AppointmentStatus::Completed
    );
}

// --------------------------------------------------
// TEST 8: RESCHEDULE AN APPOINTMENT
// --------------------------------------------------

#[test]
fn test_reschedule_appointment() {
    let mut storage = setup_hospital();

    AppointmentService::book_appointment(
        &mut storage,
        create_test_appointment(1),
    )
    .unwrap();

    let result =
        AppointmentService::reschedule_appointment(
            &mut storage,
            1,
            "21-12-2026".to_string(),
            "11:30 AM".to_string(),
        );

    assert!(result.is_ok());

    let appointment =
        AppointmentService::search_appointment_by_id(
            &storage,
            1,
        )
        .unwrap();

    assert_eq!(
        appointment.appointment_date,
        "21-12-2026"
    );

    assert_eq!(
        appointment.appointment_time,
        "11:30 AM"
    );
}

// --------------------------------------------------
// TEST 9: CANCELLED APPOINTMENT RELEASES ITS SLOT
// --------------------------------------------------

#[test]
fn test_cancelled_appointment_releases_slot() {
    let mut storage = setup_hospital();

    AppointmentService::book_appointment(
        &mut storage,
        create_test_appointment(1),
    )
    .unwrap();

    AppointmentService::cancel_appointment(
        &mut storage,
        1,
    )
    .unwrap();

    let result =
        AppointmentService::book_appointment(
            &mut storage,
            create_test_appointment(2),
        );

    assert!(result.is_ok());
    assert_eq!(storage.appointments.len(), 2);
}
