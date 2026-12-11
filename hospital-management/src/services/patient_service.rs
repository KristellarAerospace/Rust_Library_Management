use crate::errors::{HospitalError, HospitalResult};
use crate::models::{Gender, Patient, PatientStatus};
use crate::storage::{find_by_id, HospitalStorage};
use crate::traits::Validatable;

/// Business operations for managing patients against centralized storage.
pub struct PatientService;

impl PatientService {
    /// Registers a new patient after validating all fields and ensuring unique ID.
    pub fn register_patient(
        storage: &mut HospitalStorage,
        mut patient: Patient,
    ) -> HospitalResult<&Patient> {
        patient.name = patient.name.trim().to_string();
        patient.phone = patient.phone.trim().to_string();
        patient.validate()?;

        if find_by_id(storage.patients(), patient.patient_id, |p| p.patient_id).is_some() {
            return Err(HospitalError::DuplicatePatientId(patient.patient_id));
        }

        storage.patients_mut().push(patient);
        if let Err(err) = storage.persist() {
            storage.patients_mut().pop();
            return Err(err);
        }
        Ok(storage.patients().last().expect("patient was just pushed"))
    }

    /// Returns all registered patients.
    pub fn get_all_patients(storage: &HospitalStorage) -> &[Patient] {
        storage.patients()
    }

    /// Returns all patients sorted alphabetically by name (case-insensitive).
    pub fn get_patients_sorted_by_name(storage: &HospitalStorage) -> Vec<&Patient> {
        let mut patients: Vec<&Patient> = storage.patients().iter().collect();
        patients.sort_by(|a, b| {
            a.name
                .to_ascii_lowercase()
                .cmp(&b.name.to_ascii_lowercase())
                .then_with(|| a.patient_id.cmp(&b.patient_id))
        });
        patients
    }

    /// Searches for a patient by ID using the generic `find_by_id` helper.
    pub fn find_patient_by_id(storage: &HospitalStorage, patient_id: u32) -> Option<&Patient> {
        find_by_id(storage.patients(), patient_id, |p| p.patient_id)
    }

    /// Searches for patients whose names contain the given query (case-insensitive).
    pub fn search_patients_by_name<'a>(
        storage: &'a HospitalStorage,
        query: &str,
    ) -> HospitalResult<Vec<&'a Patient>> {
        let normalized = query.trim().to_ascii_lowercase();
        if normalized.is_empty() {
            return Err(HospitalError::InvalidInput(
                "Patient search name cannot be empty.".to_string(),
            ));
        }

        let matches = storage
            .patients()
            .iter()
            .filter(|p| p.name.to_ascii_lowercase().contains(&normalized))
            .collect();
        Ok(matches)
    }

    /// Updates an existing patient's details atomically after full validation.
    pub fn update_patient(
        storage: &mut HospitalStorage,
        patient_id: u32,
        name: impl Into<String>,
        age: u8,
        phone: impl Into<String>,
        gender: Gender,
    ) -> HospitalResult<&Patient> {
        let existing_status = storage
            .get_patient(patient_id)
            .ok_or(HospitalError::PatientNotFound(patient_id))?
            .status;

        let candidate = Patient {
            patient_id,
            name: name.into().trim().to_string(),
            age,
            phone: phone.into().trim().to_string(),
            gender,
            status: existing_status,
        };
        candidate.validate()?;

        let previous = storage
            .get_patient(patient_id)
            .ok_or(HospitalError::PatientNotFound(patient_id))?
            .clone();

        let target = storage
            .get_patient_mut(patient_id)
            .ok_or(HospitalError::PatientNotFound(patient_id))?;
        *target = candidate;

        if let Err(err) = storage.persist() {
            if let Some(record) = storage.get_patient_mut(patient_id) {
                *record = previous;
            }
            return Err(err);
        }

        storage
            .get_patient(patient_id)
            .ok_or(HospitalError::PatientNotFound(patient_id))
    }

    /// Marks an active patient as inactive.
    pub fn deactivate_patient(
        storage: &mut HospitalStorage,
        patient_id: u32,
    ) -> HospitalResult<&Patient> {
        let patient = storage
            .get_patient_mut(patient_id)
            .ok_or(HospitalError::PatientNotFound(patient_id))?;

        if patient.status == PatientStatus::Inactive {
            return Err(HospitalError::PatientInactive(patient_id));
        }

        patient.status = PatientStatus::Inactive;
        if let Err(err) = storage.persist() {
            if let Some(record) = storage.get_patient_mut(patient_id) {
                record.status = PatientStatus::Active;
            }
            return Err(err);
        }

        storage
            .get_patient(patient_id)
            .ok_or(HospitalError::PatientNotFound(patient_id))
    }

    /// Returns patients filtered by status (`Active` or `Inactive`).
    pub fn get_patients_by_status(
        storage: &HospitalStorage,
        status: PatientStatus,
    ) -> Vec<&Patient> {
        storage
            .patients()
            .iter()
            .filter(|p| p.status == status)
            .collect()
    }

    /// Returns all active patients.
    pub fn get_active_patients(storage: &HospitalStorage) -> Vec<&Patient> {
        Self::get_patients_by_status(storage, PatientStatus::Active)
    }

    /// Returns all inactive patients.
    pub fn get_inactive_patients(storage: &HospitalStorage) -> Vec<&Patient> {
        Self::get_patients_by_status(storage, PatientStatus::Inactive)
    }
}
