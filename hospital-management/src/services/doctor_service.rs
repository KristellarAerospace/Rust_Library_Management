use crate::errors::{HospitalError, HospitalResult};
use crate::models::Doctor;
use crate::storage::{find_by_id, HospitalStorage};
use crate::traits::Validatable;

/// Business operations for managing doctors against centralized storage.
pub struct DoctorService;

impl DoctorService {
    /// Adds a new doctor after validating fields and ensuring unique ID.
    pub fn add_doctor(
        storage: &mut HospitalStorage,
        mut doctor: Doctor,
    ) -> HospitalResult<&Doctor> {
        doctor.name = doctor.name.trim().to_string();
        doctor.specialization = doctor.specialization.trim().to_string();
        doctor.validate()?;

        if find_by_id(storage.doctors(), doctor.doctor_id, |d| d.doctor_id).is_some() {
            return Err(HospitalError::DuplicateDoctorId(doctor.doctor_id));
        }

        storage.doctors_mut().push(doctor);
        if let Err(err) = storage.persist() {
            storage.doctors_mut().pop();
            return Err(err);
        }
        Ok(storage.doctors().last().expect("doctor was just pushed"))
    }

    /// Returns all registered doctors.
    pub fn get_all_doctors(storage: &HospitalStorage) -> &[Doctor] {
        storage.doctors()
    }

    /// Searches for a doctor by ID using the generic `find_by_id` helper.
    pub fn find_doctor_by_id(storage: &HospitalStorage, doctor_id: u32) -> Option<&Doctor> {
        find_by_id(storage.doctors(), doctor_id, |d| d.doctor_id)
    }

    /// Searches doctors matching a specialization query (case-insensitive).
    pub fn search_doctors_by_specialization<'a>(
        storage: &'a HospitalStorage,
        specialization: &str,
    ) -> HospitalResult<Vec<&'a Doctor>> {
        let normalized = specialization.trim().to_ascii_lowercase();
        if normalized.is_empty() {
            return Err(HospitalError::InvalidInput(
                "Specialization query cannot be empty.".to_string(),
            ));
        }

        let matches = storage
            .doctors()
            .iter()
            .filter(|d| d.specialization.to_ascii_lowercase().contains(&normalized))
            .collect();
        Ok(matches)
    }

    /// Updates a doctor's name, specialization, and consultation fee atomically after validation.
    pub fn update_doctor(
        storage: &mut HospitalStorage,
        doctor_id: u32,
        name: impl Into<String>,
        specialization: impl Into<String>,
        consultation_fee: f64,
    ) -> HospitalResult<&Doctor> {
        let existing_availability = storage
            .get_doctor(doctor_id)
            .ok_or(HospitalError::DoctorNotFound(doctor_id))?
            .availability;

        let candidate = Doctor {
            doctor_id,
            name: name.into().trim().to_string(),
            specialization: specialization.into().trim().to_string(),
            consultation_fee,
            availability: existing_availability,
        };
        candidate.validate()?;

        let previous = storage
            .get_doctor(doctor_id)
            .ok_or(HospitalError::DoctorNotFound(doctor_id))?
            .clone();

        let target = storage
            .get_doctor_mut(doctor_id)
            .ok_or(HospitalError::DoctorNotFound(doctor_id))?;
        *target = candidate;

        if let Err(err) = storage.persist() {
            if let Some(record) = storage.get_doctor_mut(doctor_id) {
                *record = previous;
            }
            return Err(err);
        }

        storage
            .get_doctor(doctor_id)
            .ok_or(HospitalError::DoctorNotFound(doctor_id))
    }

    /// Updates a doctor's availability flag without affecting existing appointment slots.
    pub fn set_doctor_availability(
        storage: &mut HospitalStorage,
        doctor_id: u32,
        availability: bool,
    ) -> HospitalResult<&Doctor> {
        let doctor = storage
            .get_doctor_mut(doctor_id)
            .ok_or(HospitalError::DoctorNotFound(doctor_id))?;
        let previous_availability = doctor.availability;
        doctor.availability = availability;

        if let Err(err) = storage.persist() {
            if let Some(record) = storage.get_doctor_mut(doctor_id) {
                record.availability = previous_availability;
            }
            return Err(err);
        }

        storage
            .get_doctor(doctor_id)
            .ok_or(HospitalError::DoctorNotFound(doctor_id))
    }

    /// Returns all currently available doctors.
    pub fn get_available_doctors(storage: &HospitalStorage) -> Vec<&Doctor> {
        storage
            .doctors()
            .iter()
            .filter(|d| d.availability)
            .collect()
    }
}
