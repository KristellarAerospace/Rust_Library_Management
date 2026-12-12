use crate::errors::HospitalError;
use crate::models::Doctor;
use crate::storage::{HospitalStorage, find_by_id, find_by_id_mut};
use crate::traits::Validatable;

pub fn add_doctor(storage: &mut HospitalStorage, doctor: Doctor) -> Result<(), HospitalError> {
    doctor.validate().map_err(HospitalError::ValidationError)?;

    if find_by_id(&storage.doctors, doctor.doctor_id, |d| d.doctor_id).is_some() {
        return Err(HospitalError::DuplicateId(format!(
            "Doctor ID {} already exists.",
            doctor.doctor_id
        )));
    }

    storage.doctors.push(doctor);
    Ok(())
}

pub fn get_all_doctors(storage: &HospitalStorage) -> &[Doctor] {
    &storage.doctors
}

pub fn search_doctor_by_id(storage: &HospitalStorage, doctor_id: u32) -> Option<&Doctor> {
    find_by_id(&storage.doctors, doctor_id, |d| d.doctor_id)
}

pub fn search_doctors_by_specialization<'a>(
    storage: &'a HospitalStorage,
    specialization_query: &str,
) -> Vec<&'a Doctor> {
    let query = specialization_query.trim().to_lowercase();
    if query.is_empty() {
        return Vec::new();
    }
    storage
        .doctors
        .iter()
        .filter(|d| d.specialization.to_lowercase().contains(&query))
        .collect()
}

pub fn update_doctor(
    storage: &mut HospitalStorage,
    doctor_id: u32,
    name: String,
    specialization: String,
    consultation_fee: f64,
    availability: bool,
) -> Result<(), HospitalError> {
    if find_by_id(&storage.doctors, doctor_id, |d| d.doctor_id).is_none() {
        return Err(HospitalError::DoctorNotFound);
    }

    let candidate = Doctor {
        doctor_id,
        name,
        specialization,
        consultation_fee,
        availability,
    };

    candidate
        .validate()
        .map_err(HospitalError::ValidationError)?;

    let target = find_by_id_mut(&mut storage.doctors, doctor_id, |d| d.doctor_id)
        .ok_or(HospitalError::DoctorNotFound)?;
    *target = candidate;
    Ok(())
}

pub fn change_doctor_availability(
    storage: &mut HospitalStorage,
    doctor_id: u32,
    availability: bool,
) -> Result<(), HospitalError> {
    let doctor = find_by_id_mut(&mut storage.doctors, doctor_id, |d| d.doctor_id)
        .ok_or(HospitalError::DoctorNotFound)?;
    doctor.availability = availability;
    Ok(())
}
