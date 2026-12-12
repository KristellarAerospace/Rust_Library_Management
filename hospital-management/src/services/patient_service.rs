use crate::errors::HospitalError;
use crate::models::{Gender, Patient, PatientStatus};
use crate::storage::{HospitalStorage, find_by_id, find_by_id_mut};
use crate::traits::{DisplayInfo, Validatable};

/// Provides patient registration, search, update, deactivation, and listing operations.
pub struct PatientService;

impl PatientService {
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

    pub fn display_all_patients(storage: &HospitalStorage) {
        if storage.patients.is_empty() {
            println!("No patients registered.");
            return;
        }
        println!("\n--- All Registered Patients ---");
        for patient in &storage.patients {
            patient.display_info();
        }
    }

    pub fn find_patient_by_id(storage: &HospitalStorage, patient_id: u32) -> Option<&Patient> {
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
        name: Option<String>,
        age: Option<u8>,
        phone: Option<String>,
        gender: Option<Gender>,
    ) -> Result<(), HospitalError> {
        let existing = find_by_id_mut(&mut storage.patients, patient_id, |p| p.patient_id)
            .ok_or(HospitalError::PatientNotFound)?;

        let mut updated = existing.clone();
        if let Some(new_name) = name {
            updated.name = new_name;
        }
        if let Some(new_age) = age {
            updated.age = new_age;
        }
        if let Some(new_phone) = phone {
            updated.phone = new_phone;
        }
        if let Some(new_gender) = gender {
            updated.gender = new_gender;
        }

        updated.validate().map_err(HospitalError::ValidationError)?;
        *existing = updated;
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

    pub fn display_active_and_inactive_patients(storage: &HospitalStorage) {
        let active = Self::find_active_patients(storage);
        let inactive = Self::find_inactive_patients(storage);

        println!("\n--- Active Patients ({}) ---", active.len());
        if active.is_empty() {
            println!("None.");
        } else {
            for patient in active {
                patient.display_info();
            }
        }

        println!("\n--- Inactive Patients ({}) ---", inactive.len());
        if inactive.is_empty() {
            println!("None.");
        } else {
            for patient in inactive {
                patient.display_info();
            }
        }
    }

    pub fn display_active_patients(storage: &HospitalStorage) {
        let active = Self::find_active_patients(storage);
        println!("\n--- Active Patients ({}) ---", active.len());
        if active.is_empty() {
            println!("No active patients found.");
            return;
        }
        for patient in active {
            patient.display_info();
        }
    }

    /// Bonus: Returns patients sorted alphabetically by name (case-insensitive).
    pub fn list_patients_sorted_by_name(storage: &HospitalStorage) -> Vec<&Patient> {
        let mut sorted: Vec<&Patient> = storage.patients.iter().collect();
        sorted.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        sorted
    }
}
