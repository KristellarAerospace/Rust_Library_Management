use crate::errors::HospitalError;
use crate::models::Doctor;
use crate::storage::{HospitalStorage, find_by_id, find_by_id_mut};
use crate::traits::{DisplayInfo, Validatable};

/// Provides doctor creation, search, update, and availability management operations.
pub struct DoctorService;

impl DoctorService {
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

    pub fn display_all_doctors(storage: &HospitalStorage) {
        if storage.doctors.is_empty() {
            println!("No doctors registered.");
            return;
        }
        println!("\n--- All Doctors ---");
        for doctor in &storage.doctors {
            doctor.display_info();
        }
    }

    pub fn find_doctor_by_id(storage: &HospitalStorage, doctor_id: u32) -> Option<&Doctor> {
        find_by_id(&storage.doctors, doctor_id, |d| d.doctor_id)
    }

    pub fn find_doctors_by_specialization<'a>(
        storage: &'a HospitalStorage,
        specialization: &str,
    ) -> Vec<&'a Doctor> {
        let query = specialization.trim().to_lowercase();
        if query.is_empty() {
            return Vec::new();
        }
        storage
            .doctors
            .iter()
            .filter(|d| d.specialization.to_lowercase().contains(&query))
            .collect()
    }

    pub fn display_doctors_by_specialization(storage: &HospitalStorage, specialization: &str) {
        let matches = Self::find_doctors_by_specialization(storage, specialization);
        println!(
            "\n--- Doctors matching specialization '{}' ({}) ---",
            specialization.trim(),
            matches.len()
        );
        if matches.is_empty() {
            println!("No matching doctors found.");
            return;
        }
        for doctor in matches {
            doctor.display_info();
        }
    }

    pub fn update_doctor(
        storage: &mut HospitalStorage,
        doctor_id: u32,
        name: Option<String>,
        specialization: Option<String>,
        consultation_fee: Option<f64>,
    ) -> Result<(), HospitalError> {
        let existing = find_by_id_mut(&mut storage.doctors, doctor_id, |d| d.doctor_id)
            .ok_or(HospitalError::DoctorNotFound)?;

        let mut updated = existing.clone();
        if let Some(new_name) = name {
            updated.name = new_name;
        }
        if let Some(new_spec) = specialization {
            updated.specialization = new_spec;
        }
        if let Some(new_fee) = consultation_fee {
            updated.consultation_fee = new_fee;
        }

        updated.validate().map_err(HospitalError::ValidationError)?;
        *existing = updated;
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
}
