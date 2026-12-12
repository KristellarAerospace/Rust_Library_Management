use hospital_management::errors::HospitalError;
use hospital_management::models::{Appointment, AppointmentStatus, Doctor, Gender, Patient};
use hospital_management::services::{AppointmentService, DoctorService, PatientService};

fn setup() -> (PatientService, DoctorService, AppointmentService) {
    let mut patients = PatientService::new();
    patients
        .register(Patient::new(1, "Asha Roy", 34, "9830012345", Gender::Female))
        .unwrap();
    patients
        .register(Patient::new(2, "Rahul Das", 41, "9830054321", Gender::Male))
        .unwrap();

    let mut doctors = DoctorService::new();
    doctors
        .add(Doctor::new(1, "Dr. Sen", "Cardiology", 800.0, true))
        .unwrap();
    doctors
        .add(Doctor::new(2, "Dr. Iyer", "Dermatology", 600.0, true))
        .unwrap();

    (patients, doctors, AppointmentService::new())
}

fn appointment(id: u32, patient: u32, doctor: u32, date: &str, time: &str) -> Appointment {
    Appointment::new(id, patient, doctor, date, time)
}

#[test]
fn book_for_active_patient_and_available_doctor_succeeds() {
    let (patients, doctors, mut appointments) = setup();
    let result = appointments.book(appointment(1, 1, 1, "2026-12-15", "10:00"), &patients, &doctors);
    assert!(result.is_ok());
    assert_eq!(
        appointments.find(1).unwrap().status,
        AppointmentStatus::Scheduled
    );
}

#[test]
fn book_for_inactive_patient_fails() {
    let (mut patients, doctors, mut appointments) = setup();
    patients.deactivate(1).unwrap();
    let result = appointments.book(appointment(1, 1, 1, "2026-12-15", "10:00"), &patients, &doctors);
    assert_eq!(result, Err(HospitalError::PatientInactive(1)));
}

#[test]
fn book_with_unavailable_doctor_fails() {
    let (patients, mut doctors, mut appointments) = setup();
    doctors.set_availability(1, false).unwrap();
    let result = appointments.book(appointment(1, 1, 1, "2026-12-15", "10:00"), &patients, &doctors);
    assert_eq!(result, Err(HospitalError::DoctorUnavailable(1)));
}

#[test]
fn book_occupied_doctor_slot_fails() {
    let (patients, doctors, mut appointments) = setup();
    appointments
        .book(appointment(1, 1, 1, "2026-12-15", "10:00"), &patients, &doctors)
        .unwrap();
    let result = appointments.book(appointment(2, 2, 1, "2026-12-15", "10:00"), &patients, &doctors);
    assert!(matches!(result, Err(HospitalError::SlotAlreadyBooked { .. })));
    assert_eq!(appointments.all().len(), 1);
}

#[test]
fn same_time_with_different_doctor_is_allowed() {
    let (patients, doctors, mut appointments) = setup();
    appointments
        .book(appointment(1, 1, 1, "2026-12-15", "10:00"), &patients, &doctors)
        .unwrap();
    let result = appointments.book(appointment(2, 2, 2, "2026-12-15", "10:00"), &patients, &doctors);
    assert!(result.is_ok());
}

#[test]
fn reschedule_to_free_slot_updates_appointment() {
    let (patients, doctors, mut appointments) = setup();
    appointments
        .book(appointment(1, 1, 1, "2026-12-15", "10:00"), &patients, &doctors)
        .unwrap();
    appointments.reschedule(1, "2026-12-16", "11:30").unwrap();
    let updated = appointments.find(1).unwrap();
    assert_eq!(updated.appointment_date, "2026-12-16");
    assert_eq!(updated.appointment_time, "11:30");
}

#[test]
fn reschedule_to_occupied_slot_fails() {
    let (patients, doctors, mut appointments) = setup();
    appointments
        .book(appointment(1, 1, 1, "2026-12-15", "10:00"), &patients, &doctors)
        .unwrap();
    appointments
        .book(appointment(2, 2, 1, "2026-12-15", "11:00"), &patients, &doctors)
        .unwrap();
    let result = appointments.reschedule(2, "2026-12-15", "10:00");
    assert!(matches!(result, Err(HospitalError::SlotAlreadyBooked { .. })));
    assert_eq!(appointments.find(2).unwrap().appointment_time, "11:00");
}

#[test]
fn cancel_scheduled_appointment_sets_cancelled() {
    let (patients, doctors, mut appointments) = setup();
    appointments
        .book(appointment(1, 1, 1, "2026-12-15", "10:00"), &patients, &doctors)
        .unwrap();
    appointments.cancel(1).unwrap();
    assert_eq!(
        appointments.find(1).unwrap().status,
        AppointmentStatus::Cancelled
    );
}

#[test]
fn complete_cancelled_appointment_fails() {
    let (patients, doctors, mut appointments) = setup();
    appointments
        .book(appointment(1, 1, 1, "2026-12-15", "10:00"), &patients, &doctors)
        .unwrap();
    appointments.cancel(1).unwrap();
    let result = appointments.complete(1);
    assert!(matches!(result, Err(HospitalError::InvalidAppointment(_))));
}

#[test]
fn cancel_completed_appointment_fails() {
    let (patients, doctors, mut appointments) = setup();
    appointments
        .book(appointment(1, 1, 1, "2026-12-15", "10:00"), &patients, &doctors)
        .unwrap();
    appointments.complete(1).unwrap();
    let result = appointments.cancel(1);
    assert!(matches!(result, Err(HospitalError::InvalidAppointment(_))));
    assert_eq!(
        appointments.find(1).unwrap().status,
        AppointmentStatus::Completed
    );
}

#[test]
fn slot_can_be_booked_again_after_cancellation() {
    let (patients, doctors, mut appointments) = setup();
    appointments
        .book(appointment(1, 1, 1, "2026-12-15", "10:00"), &patients, &doctors)
        .unwrap();
    appointments.cancel(1).unwrap();
    let result = appointments.book(appointment(2, 2, 1, "2026-12-15", "10:00"), &patients, &doctors);
    assert!(result.is_ok());
}

#[test]
fn booking_with_unknown_patient_or_doctor_fails() {
    let (patients, doctors, mut appointments) = setup();
    let unknown_patient =
        appointments.book(appointment(1, 99, 1, "2026-12-15", "10:00"), &patients, &doctors);
    assert_eq!(unknown_patient, Err(HospitalError::PatientNotFound(99)));
    let unknown_doctor =
        appointments.book(appointment(2, 1, 99, "2026-12-15", "10:00"), &patients, &doctors);
    assert_eq!(unknown_doctor, Err(HospitalError::DoctorNotFound(99)));
}

#[test]
fn duplicate_appointment_id_fails() {
    let (patients, doctors, mut appointments) = setup();
    appointments
        .book(appointment(1, 1, 1, "2026-12-15", "10:00"), &patients, &doctors)
        .unwrap();
    let result = appointments.book(appointment(1, 2, 2, "2026-12-16", "09:00"), &patients, &doctors);
    assert_eq!(result, Err(HospitalError::DuplicateAppointmentId(1)));
}

#[test]
fn invalid_date_or_time_is_rejected() {
    let (patients, doctors, mut appointments) = setup();
    let bad_date = appointments.book(appointment(1, 1, 1, "15-12-2026", "10:00"), &patients, &doctors);
    assert!(matches!(bad_date, Err(HospitalError::ValidationError(_))));
    let bad_time = appointments.book(appointment(2, 1, 1, "2026-12-15", "25:00"), &patients, &doctors);
    assert!(matches!(bad_time, Err(HospitalError::ValidationError(_))));
}

#[test]
fn revenue_counts_only_completed_appointments() {
    let (patients, doctors, mut appointments) = setup();
    appointments
        .book(appointment(1, 1, 1, "2026-12-15", "10:00"), &patients, &doctors)
        .unwrap();
    appointments
        .book(appointment(2, 2, 2, "2026-12-15", "11:00"), &patients, &doctors)
        .unwrap();
    appointments
        .book(appointment(3, 1, 2, "2026-12-16", "11:00"), &patients, &doctors)
        .unwrap();
    appointments.complete(1).unwrap();
    appointments.complete(2).unwrap();
    appointments.cancel(3).unwrap();
    assert_eq!(appointments.completed_count(), 2);
    assert_eq!(appointments.with_status(AppointmentStatus::Cancelled).len(), 1);
    assert_eq!(appointments.total_revenue(&patients, &doctors), 1400.0);
}

#[test]
fn history_is_sorted_by_date_and_time() {
    let (patients, doctors, mut appointments) = setup();
    appointments
        .book(appointment(1, 1, 1, "2026-12-20", "09:00"), &patients, &doctors)
        .unwrap();
    appointments
        .book(appointment(2, 1, 2, "2026-12-10", "15:00"), &patients, &doctors)
        .unwrap();
    let history = appointments.history_for_patient(1, &patients, &doctors);
    assert_eq!(history.len(), 2);
    assert_eq!(history[0].appointment.appointment_id, 2);
    assert_eq!(history[1].appointment.appointment_id, 1);
}
