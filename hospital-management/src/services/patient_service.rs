use crate::errors::HospitalError;
use crate::models::{Gender, Patient, PatientStatus};
use crate::storage::{HospitalStorage, find_by_id, find_by_id_mut};
use crate::traits::Validatable;

pub fn register_patient(
    storage: &mut HospitalStorage,
    patient: Patient,
) -> Result<(), HospitalError> {
    patient.validate().map_err(HospitalError::ValidationError)?;

    if find_by_id(&storage.patients, patient.patient_id, |p| p.patient_id).is_some() {
        return Err(HospitalError::DuplicateId(format!(
            "Patient ID {} already exists.",
            patient.patient_id
        )));
    }

    storage.patients.push(patient);
    Ok(())
}

pub fn get_all_patients(storage: &HospitalStorage) -> &[Patient] {
    &storage.patients
}

pub fn get_patients_sorted_by_name(storage: &HospitalStorage) -> Vec<&Patient> {
    let mut sorted: Vec<&Patient> = storage.patients.iter().collect();
    sorted.sort_by_key(|p| p.name.to_lowercase());
    sorted
}

pub fn search_patient_by_id(storage: &HospitalStorage, patient_id: u32) -> Option<&Patient> {
    find_by_id(&storage.patients, patient_id, |p| p.patient_id)
}

pub fn search_patients_by_name<'a>(
    storage: &'a HospitalStorage,
    name_query: &str,
) -> Vec<&'a Patient> {
    let query = name_query.trim().to_lowercase();
    if query.is_empty() {
        return Vec::new();
    }
    storage
        .patients
        .iter()
        .filter(|p| p.name.to_lowercase().contains(&query))
        .collect()
}

pub fn update_patient(
    storage: &mut HospitalStorage,
    patient_id: u32,
    name: String,
    age: u8,
    phone: String,
    gender: Gender,
) -> Result<(), HospitalError> {
    let current_status = find_by_id(&storage.patients, patient_id, |p| p.patient_id)
        .map(|p| p.status)
        .ok_or(HospitalError::PatientNotFound)?;

    let candidate = Patient {
        patient_id,
        name,
        age,
        phone,
        gender,
        status: current_status,
    };

    candidate
        .validate()
        .map_err(HospitalError::ValidationError)?;

    let target = find_by_id_mut(&mut storage.patients, patient_id, |p| p.patient_id)
        .ok_or(HospitalError::PatientNotFound)?;
    *target = candidate;
    Ok(())
}

pub fn deactivate_patient(
    storage: &mut HospitalStorage,
    patient_id: u32,
) -> Result<(), HospitalError> {
    let patient = find_by_id_mut(&mut storage.patients, patient_id, |p| p.patient_id)
        .ok_or(HospitalError::PatientNotFound)?;
    patient.status = PatientStatus::Inactive;
    Ok(())
}

pub fn activate_patient(
    storage: &mut HospitalStorage,
    patient_id: u32,
) -> Result<(), HospitalError> {
    let patient = find_by_id_mut(&mut storage.patients, patient_id, |p| p.patient_id)
        .ok_or(HospitalError::PatientNotFound)?;
    patient.status = PatientStatus::Active;
    Ok(())
}

pub fn find_active_patients(storage: &HospitalStorage) -> Vec<&Patient> {
    storage
        .patients
        .iter()
        .filter(|p| p.status == PatientStatus::Active)
        .collect()
}

pub fn find_inactive_patients(storage: &HospitalStorage) -> Vec<&Patient> {
    storage
        .patients
        .iter()
        .filter(|p| p.status == PatientStatus::Inactive)
        .collect()
}
