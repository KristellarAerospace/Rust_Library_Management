use crate::models::{Appointment, Doctor, Patient};
use crate::errors::HospitalResult;
use std::fs;
use std::path::Path;

const PATIENTS_FILE: &str = "data/patients.json";
const DOCTORS_FILE: &str = "data/doctors.json";
const APPOINTMENTS_FILE: &str = "data/appointments.json";

pub fn ensure_data_dir() -> HospitalResult<()> {
    fs::create_dir_all("data").map_err(|e| crate::errors::HospitalError::InvalidInput(e.to_string()))
}

pub fn save_patients(patients: &[Patient]) -> HospitalResult<()> {
    ensure_data_dir()?;
    let json = serde_json::to_string_pretty(patients).map_err(|e| crate::errors::HospitalError::InvalidInput(e.to_string()))?;
    fs::write(PATIENTS_FILE, json).map_err(|e| crate::errors::HospitalError::InvalidInput(e.to_string()))
}

pub fn load_patients() -> HospitalResult<Vec<Patient>> {
    if !Path::new(PATIENTS_FILE).exists() {
        return Ok(Vec::new());
    }
    let json = fs::read_to_string(PATIENTS_FILE).map_err(|e| crate::errors::HospitalError::InvalidInput(e.to_string()))?;
    let patients = serde_json::from_str(&json).map_err(|e| crate::errors::HospitalError::InvalidInput(e.to_string()))?;
    Ok(patients)
}

pub fn save_doctors(doctors: &[Doctor]) -> HospitalResult<()> {
    ensure_data_dir()?;
    let json = serde_json::to_string_pretty(doctors).map_err(|e| crate::errors::HospitalError::InvalidInput(e.to_string()))?;
    fs::write(DOCTORS_FILE, json).map_err(|e| crate::errors::HospitalError::InvalidInput(e.to_string()))
}

pub fn load_doctors() -> HospitalResult<Vec<Doctor>> {
    if !Path::new(DOCTORS_FILE).exists() {
        return Ok(Vec::new());
    }
    let json = fs::read_to_string(DOCTORS_FILE).map_err(|e| crate::errors::HospitalError::InvalidInput(e.to_string()))?;
    let doctors = serde_json::from_str(&json).map_err(|e| crate::errors::HospitalError::InvalidInput(e.to_string()))?;
    Ok(doctors)
}

pub fn save_appointments(appointments: &[Appointment]) -> HospitalResult<()> {
    ensure_data_dir()?;
    let json = serde_json::to_string_pretty(appointments).map_err(|e| crate::errors::HospitalError::InvalidInput(e.to_string()))?;
    fs::write(APPOINTMENTS_FILE, json).map_err(|e| crate::errors::HospitalError::InvalidInput(e.to_string()))
}

pub fn load_appointments() -> HospitalResult<Vec<Appointment>> {
    if !Path::new(APPOINTMENTS_FILE).exists() {
        return Ok(Vec::new());
    }
    let json = fs::read_to_string(APPOINTMENTS_FILE).map_err(|e| crate::errors::HospitalError::InvalidInput(e.to_string()))?;
    let appointments = serde_json::from_str(&json).map_err(|e| crate::errors::HospitalError::InvalidInput(e.to_string()))?;
    Ok(appointments)
}

pub fn save_all(patients: &[Patient], doctors: &[Doctor], appointments: &[Appointment]) -> HospitalResult<()> {
    save_patients(patients)?;
    save_doctors(doctors)?;
    save_appointments(appointments)?;
    Ok(())
}

pub fn load_all() -> HospitalResult<(Vec<Patient>, Vec<Doctor>, Vec<Appointment>)> {
    let patients = load_patients()?;
    let doctors = load_doctors()?;
    let appointments = load_appointments()?;
    Ok((patients, doctors, appointments))
}