use hospital_management::{
    Appointment, AppointmentStatus, Doctor, Gender, Hospital, HospitalError, Patient,
};
use hospital_management::services::find_by_id;
use hospital_management::traits::{Calculable, Validatable};

fn sample_hospital() -> Hospital {
    let mut hospital = Hospital::new();
    hospital.register_patient(Patient::new(1, "Asha", 29, "9000000001", Gender::Female)).unwrap();
    hospital.add_doctor(Doctor::new(10, "Dr Rao", "Cardiology", 700.0)).unwrap();
    hospital
}

fn booking(id: u32, patient: u32, doctor: u32, date: &str, time: &str) -> Appointment {
    Appointment::new(id, patient, doctor, date, time)
}

#[test]
fn register_valid_patient_succeeds() {
    let mut h = Hospital::new();
    assert!(h.register_patient(Patient::new(1, "Asha", 29, "9000000001", Gender::Female)).is_ok());
}

#[test]
fn duplicate_patient_id_is_rejected() {
    let mut h = sample_hospital();
    let result = h.register_patient(Patient::new(1, "Other", 30, "9000000002", Gender::Other));
    assert_eq!(result, Err(HospitalError::DuplicatePatientId));
}

#[test]
fn existing_patient_can_be_found() {
    let h = sample_hospital();
    assert_eq!(h.get_patient(1).unwrap().name, "Asha");
}

#[test]
fn missing_patient_returns_none() {
    let h = sample_hospital();
    assert!(h.get_patient(999).is_none());
}

#[test]
fn valid_doctor_can_be_added() {
    let mut h = Hospital::new();
    assert!(h.add_doctor(Doctor::new(10, "Dr Rao", "Cardiology", 700.0)).is_ok());
}

#[test]
fn active_patient_and_available_doctor_can_book() {
    let mut h = sample_hospital();
    assert!(h.book_appointment(booking(100, 1, 10, "2026-12-15", "10:00")).is_ok());
}

#[test]
fn inactive_patient_cannot_book() {
    let mut h = sample_hospital();
    h.deactivate_patient(1).unwrap();
    assert_eq!(h.book_appointment(booking(100, 1, 10, "2026-12-15", "10:00")), Err(HospitalError::PatientInactive));
}

#[test]
fn unavailable_doctor_cannot_be_booked() {
    let mut h = sample_hospital();
    h.set_doctor_availability(10, false).unwrap();
    assert_eq!(h.book_appointment(booking(100, 1, 10, "2026-12-15", "10:00")), Err(HospitalError::DoctorUnavailable));
}

#[test]
fn occupied_doctor_slot_is_rejected() {
    let mut h = sample_hospital();
    h.book_appointment(booking(100, 1, 10, "2026-12-15", "10:00")).unwrap();
    h.register_patient(Patient::new(2, "Ravi", 34, "9000000003", Gender::Male)).unwrap();
    assert_eq!(h.book_appointment(booking(101, 2, 10, "2026-12-15", "10:00")), Err(HospitalError::SlotAlreadyBooked));
}

#[test]
fn appointment_can_be_rescheduled_to_free_slot() {
    let mut h = sample_hospital();
    h.book_appointment(booking(100, 1, 10, "2026-12-15", "10:00")).unwrap();
    assert!(h.reschedule_appointment(100, "2026-12-16".into(), "11:00".into()).is_ok());
    assert_eq!(h.appointments[0].appointment_date, "2026-12-16");
}

#[test]
fn scheduled_appointment_can_be_cancelled() {
    let mut h = sample_hospital();
    h.book_appointment(booking(100, 1, 10, "2026-12-15", "10:00")).unwrap();
    h.cancel_appointment(100).unwrap();
    assert_eq!(h.appointments[0].status, AppointmentStatus::Cancelled);
}

#[test]
fn cancelled_appointment_cannot_be_completed() {
    let mut h = sample_hospital();
    h.book_appointment(booking(100, 1, 10, "2026-12-15", "10:00")).unwrap();
    h.cancel_appointment(100).unwrap();
    assert_eq!(h.complete_appointment(100), Err(HospitalError::InvalidAppointment));
}

#[test]
fn cancelled_slot_can_be_booked_again() {
    let mut h = sample_hospital();
    h.register_patient(Patient::new(2, "Ravi", 34, "9000000003", Gender::Male)).unwrap();
    h.book_appointment(booking(100, 1, 10, "2026-12-15", "10:00")).unwrap();
    h.cancel_appointment(100).unwrap();
    assert!(h.book_appointment(booking(101, 2, 10, "2026-12-15", "10:00")).is_ok());
}

#[test]
fn completed_appointment_contributes_to_revenue() {
    let mut h = sample_hospital();
    h.book_appointment(booking(100, 1, 10, "2026-12-15", "10:00")).unwrap();
    h.complete_appointment(100).unwrap();
    assert_eq!(h.completed_revenue(), 700.0);
    assert_eq!(h.completed_count(), 1);
}

#[test]
fn generic_find_by_id_returns_matching_record() {
    let h = sample_hospital();
    let found = find_by_id(&h.patients, 1, |p| p.patient_id).unwrap();
    assert_eq!(found.name, "Asha");
}

#[test]
fn model_validation_rejects_empty_patient_name() {
    let patient = Patient::new(5, "   ", 20, "123", Gender::Other);
    assert!(patient.validate().is_err());
}

#[test]
fn doctor_calculates_consultation_fee() {
    let doctor = Doctor::new(3, "Dr Sen", "ENT", 450.0);
    assert_eq!(doctor.calculate_fee(), 450.0);
}
