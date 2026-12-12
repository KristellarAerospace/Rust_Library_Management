#[path = "../src/models/mod.rs"]
mod models;

#[path = "../src/services/mod.rs"]
mod services;

#[path = "../src/traits.rs"]
mod traits;

#[path = "../src/errors.rs"]
mod errors;

#[path = "../src/storage.rs"]
mod storage;

use crate::models::patient::{Patient, Gender, PatientStatus};
use crate::models::doctor::Doctor;
use crate::models::appointment::{Appointment, AppointmentStatus};
use crate::storage::Hospital;
use crate::errors::HospitalError;

fn hospital() -> Hospital {
    let mut hospital = Hospital::new();
    hospital.register_patient(Patient {
        patient_id: 1,
        name: String::from("Amit"),
        age: 24,
        phone: String::from("9876543210"),
        gender: Gender::Male,
        status: PatientStatus::Active,
    }).unwrap();
    hospital.add_doctor(Doctor {
        doctor_id: 1,
        name: String::from("Dr. Roy"),
        specialization: String::from("Cardiology"),
        consultation_fee: 500.0,
        availability: true,
    }).unwrap();
    hospital
}

fn appointment(id: u32) -> Appointment {
    Appointment {
        appointment_id: id,
        patient_id: 1,
        doctor_id: 1,
        appointment_date: String::from("2026-12-15"),
        appointment_time: String::from("10:00"),
        status: AppointmentStatus::Scheduled,
    }
}

#[test]
fn book_valid_appointment() {
    let mut h = hospital();
    assert!(h.book_appointment(appointment(1)).is_ok());
}

#[test]
fn inactive_patient() {
    let mut h = hospital();
    h.deactivate_patient(1).unwrap();
    assert_eq!(h.book_appointment(appointment(1)), Err(HospitalError::PatientInactive));
}

#[test]
fn unavailable_doctor() {
    let mut h = hospital();
    h.change_availability(1, false).unwrap();
    assert_eq!(h.book_appointment(appointment(1)), Err(HospitalError::DoctorUnavailable));
}

#[test]
fn occupied_slot() {
    let mut h = hospital();
    h.book_appointment(appointment(1)).unwrap();
    assert_eq!(h.book_appointment(appointment(2)), Err(HospitalError::SlotAlreadyBooked));
}

#[test]
fn reschedule_appointment() {
    let mut h = hospital();
    h.book_appointment(appointment(1)).unwrap();
    assert!(h.reschedule_appointment(1, String::from("2026-12-16"), String::from("11:00")).is_ok());
    let a = h.search_appointment(1).unwrap();
    assert_eq!(a.appointment_date, "2026-12-16");
    assert_eq!(a.appointment_time, "11:00");
}

#[test]
fn cancel_appointment() {
    let mut h = hospital();
    h.book_appointment(appointment(1)).unwrap();
    h.cancel_appointment(1).unwrap();
    assert_eq!(h.search_appointment(1).unwrap().status, AppointmentStatus::Cancelled);
}

#[test]
fn complete_cancelled_appointment() {
    let mut h = hospital();
    h.book_appointment(appointment(1)).unwrap();
    h.cancel_appointment(1).unwrap();
    assert_eq!(h.complete_appointment(1), Err(HospitalError::InvalidAppointment));
}

#[test]
fn reuse_cancelled_slot() {
    let mut h = hospital();
    h.book_appointment(appointment(1)).unwrap();
    h.cancel_appointment(1).unwrap();
    assert!(h.book_appointment(appointment(2)).is_ok());
}

#[test]
fn cancel_completed_appointment() {
    let mut h = hospital();
    h.book_appointment(appointment(1)).unwrap();
    h.complete_appointment(1).unwrap();
    assert_eq!(h.cancel_appointment(1), Err(HospitalError::InvalidAppointment));
    assert_eq!(h.total_revenue(), 500.0);
}

#[test]
fn duplicate_appointment() {
    let mut h = hospital();
    h.book_appointment(appointment(1)).unwrap();
    assert_eq!(h.book_appointment(appointment(1)), Err(HospitalError::DuplicateId));
}
