//! Sample records shared by the integration tests.
#![allow(dead_code)] // each test file uses a different subset

use hospital_management::models::{Doctor, Gender, Patient, PatientStatus};
use hospital_management::services::{AppointmentService, Booking, DoctorService, PatientService};

pub fn patient(id: u32, name: &str) -> Patient {
    Patient {
        patient_id: id,
        name: name.to_string(),
        age: 30,
        phone: "9876543210".to_string(),
        gender: Gender::Other,
        status: PatientStatus::Active,
    }
}

pub fn doctor(id: u32, specialization: &str, fee: f64) -> Doctor {
    Doctor {
        doctor_id: id,
        name: format!("Dr. {id}"),
        specialization: specialization.to_string(),
        consultation_fee: fee,
        availability: true,
    }
}

pub fn booking(id: u32, patient_id: u32, doctor_id: u32, time: &str) -> Booking {
    Booking {
        appointment_id: id,
        patient_id,
        doctor_id,
        date: "2026-12-15".to_string(),
        time: time.to_string(),
    }
}

/// Two patients, two doctors and no appointments.
pub fn hospital() -> (PatientService, DoctorService, AppointmentService) {
    let mut patients = PatientService::new();
    patients.register(patient(1, "Asha Rao")).unwrap();
    patients.register(patient(2, "Vikram Shah")).unwrap();
    let mut doctors = DoctorService::new();
    doctors.add(doctor(10, "Cardiology", 800.0)).unwrap();
    doctors.add(doctor(20, "Dermatology", 500.0)).unwrap();
    (patients, doctors, AppointmentService::new())
}
