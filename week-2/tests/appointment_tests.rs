//! Integration tests for booking rules, the status state machine and reports.

use hospital_management::errors::HospitalError;
use hospital_management::models::{Appointment, AppointmentStatus, Doctor, Gender, Patient};
use hospital_management::storage::Storage;

/// Patient 1 is active, patient 2 is inactive. Doctor 10 (fee 500) is
/// available, doctor 11 is not. Appointment 100 is already booked with doctor
/// 10 on 2026-01-10 at 10:00.
fn setup() -> Storage {
    let mut h = Storage::default();
    h.register_patient(Patient::new(1, "Alice", 30, "9876543210", Gender::Female))
        .unwrap();
    h.register_patient(Patient::new(2, "Bob", 45, "9123456780", Gender::Male))
        .unwrap();
    h.deactivate_patient(2).unwrap();
    h.add_doctor(Doctor::new(10, "Dr. Rao", "Cardiology", 500.0))
        .unwrap();
    h.add_doctor(Doctor::new(11, "Dr. Sen", "Neurology", 700.0))
        .unwrap();
    h.set_doctor_availability(11, false).unwrap();
    h.book_appointment(Appointment::new(100, 1, 10, "2026-01-10", "10:00"))
        .unwrap();
    h
}

fn status(h: &Storage, id: u32) -> AppointmentStatus {
    h.appointment(id).unwrap().status
}

#[test]
fn book_for_active_patient_and_available_doctor() {
    let mut h = setup();
    assert_eq!(
        h.book_appointment(Appointment::new(101, 1, 10, "2026-01-10", "11:00")),
        Ok(())
    );
    assert_eq!(h.appointments_for_patient(1).len(), 2);
}

#[test]
fn book_for_inactive_patient_fails() {
    let mut h = setup();
    let r = h.book_appointment(Appointment::new(101, 2, 10, "2026-01-10", "11:00"));
    assert_eq!(r, Err(HospitalError::PatientInactive));
}

#[test]
fn book_with_unavailable_doctor_fails() {
    let mut h = setup();
    let r = h.book_appointment(Appointment::new(101, 1, 11, "2026-01-10", "11:00"));
    assert_eq!(r, Err(HospitalError::DoctorUnavailable));
}

#[test]
fn book_occupied_slot_fails() {
    let mut h = setup();
    let r = h.book_appointment(Appointment::new(101, 1, 10, "2026-01-10", "10:00"));
    assert_eq!(r, Err(HospitalError::SlotAlreadyBooked));
}

#[test]
fn book_with_bad_references_or_input_fails() {
    let mut h = setup();
    let dup = Appointment::new(100, 1, 10, "2026-01-11", "10:00");
    assert_eq!(
        h.book_appointment(dup),
        Err(HospitalError::DuplicateId(100))
    );
    let ghost_patient = Appointment::new(101, 9, 10, "2026-01-11", "10:00");
    assert_eq!(
        h.book_appointment(ghost_patient),
        Err(HospitalError::PatientNotFound)
    );
    let ghost_doctor = Appointment::new(101, 1, 99, "2026-01-11", "10:00");
    assert_eq!(
        h.book_appointment(ghost_doctor),
        Err(HospitalError::DoctorNotFound)
    );
    let bad_time = Appointment::new(101, 1, 10, "2026-01-11", "9:00");
    assert!(matches!(
        h.book_appointment(bad_time),
        Err(HospitalError::Invalid(_))
    ));
}

#[test]
fn reschedule_to_free_slot_updates_appointment() {
    let mut h = setup();
    h.reschedule_appointment(100, "2026-01-12", "09:30")
        .unwrap();
    let a = h.appointment(100).unwrap();
    assert_eq!(
        (a.appointment_date.as_str(), a.appointment_time.as_str()),
        ("2026-01-12", "09:30")
    );
}

#[test]
fn reschedule_into_taken_slot_leaves_original() {
    let mut h = setup();
    h.book_appointment(Appointment::new(101, 1, 10, "2026-01-10", "11:00"))
        .unwrap();
    assert_eq!(
        h.reschedule_appointment(101, "2026-01-10", "10:00"),
        Err(HospitalError::SlotAlreadyBooked)
    );
    assert_eq!(h.appointment(101).unwrap().appointment_time, "11:00");
}

#[test]
fn cancel_scheduled_appointment() {
    let mut h = setup();
    h.cancel_appointment(100).unwrap();
    assert_eq!(status(&h, 100), AppointmentStatus::Cancelled);
}

#[test]
fn complete_cancelled_appointment_fails() {
    let mut h = setup();
    h.cancel_appointment(100).unwrap();
    assert_eq!(
        h.complete_appointment(100),
        Err(HospitalError::InvalidAppointment)
    );
}

#[test]
fn cancel_completed_appointment_fails() {
    let mut h = setup();
    h.complete_appointment(100).unwrap();
    assert_eq!(
        h.cancel_appointment(100),
        Err(HospitalError::InvalidAppointment)
    );
    assert_eq!(status(&h, 100), AppointmentStatus::Completed);
}

#[test]
fn cancelled_slot_can_be_rebooked() {
    let mut h = setup();
    h.cancel_appointment(100).unwrap();
    assert_eq!(
        h.book_appointment(Appointment::new(101, 1, 10, "2026-01-10", "10:00")),
        Ok(())
    );
}

#[test]
fn reports_count_revenue_and_sort_by_time() {
    let mut h = setup();
    h.book_appointment(Appointment::new(101, 1, 10, "2026-01-10", "08:00"))
        .unwrap();
    h.book_appointment(Appointment::new(102, 1, 10, "2026-01-11", "08:00"))
        .unwrap();
    h.complete_appointment(100).unwrap();
    h.complete_appointment(101).unwrap();
    h.cancel_appointment(102).unwrap();
    assert_eq!(
        h.appointments_by_status(AppointmentStatus::Completed).len(),
        2
    );
    assert_eq!(
        h.appointments_by_status(AppointmentStatus::Cancelled).len(),
        1
    );
    // Only the two completed visits count: 2 x 500. The cancelled one adds nothing.
    assert_eq!(h.total_revenue(), 1000.0);
    let day: Vec<u32> = h
        .daily_report("2026-01-10")
        .iter()
        .map(|a| a.appointment_id)
        .collect();
    assert_eq!(day, [101, 100]);
}
