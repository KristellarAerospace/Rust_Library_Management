//! Patient operations: register, look up, search, update, deactivate.

use crate::errors::HospitalError;
use crate::models::{Patient, PatientStatus};
use crate::storage::{Storage, find_by_id, find_by_id_mut};
use crate::traits::Validatable;

impl Storage {
    /// Validates `patient` and takes ownership of it.
    ///
    /// # Errors
    /// `Invalid` if a field is bad, `DuplicateId` if the ID is already taken.
    pub fn register_patient(&mut self, patient: Patient) -> Result<(), HospitalError> {
        patient.validate()?;
        if self.patient(patient.patient_id).is_some() {
            return Err(HospitalError::DuplicateId(patient.patient_id));
        }
        self.patients.push(patient);
        Ok(())
    }

    /// All patients in registration order, as a borrowed slice. Nothing is cloned.
    pub fn patients(&self) -> &[Patient] {
        &self.patients
    }

    /// `None` when there's no such patient. Absence is a normal search result here, not an error.
    pub fn patient(&self, id: u32) -> Option<&Patient> {
        find_by_id(&self.patients, id, |p| p.patient_id)
    }

    /// Case-insensitive substring match on the name, so "ali" finds "Alice".
    pub fn search_patients_by_name(&self, query: &str) -> Vec<&Patient> {
        let query = query.trim().to_lowercase();
        self.patients
            .iter()
            .filter(|p| p.name.to_lowercase().contains(&query))
            .collect()
    }

    /// Replaces the stored patient with the same ID by `updated`, keeping the old status.
    /// I keep the status on purpose: deactivating goes through
    /// `deactivate_patient`, so an edit form can't reactivate anyone by accident.
    ///
    /// # Errors
    /// `Invalid` if `updated` fails validation, `PatientNotFound` if the ID is unknown.
    pub fn update_patient(&mut self, updated: Patient) -> Result<(), HospitalError> {
        updated.validate()?;
        let stored = find_by_id_mut(&mut self.patients, updated.patient_id, |p| p.patient_id)
            .ok_or(HospitalError::PatientNotFound)?;
        *stored = Patient {
            status: stored.status,
            ..updated
        };
        Ok(())
    }

    /// Marks a patient `Inactive`. The record stays, because their appointment
    /// history still points at it, but they can't book anything new.
    ///
    /// # Errors
    /// `PatientNotFound` if the ID is unknown.
    pub fn deactivate_patient(&mut self, id: u32) -> Result<(), HospitalError> {
        find_by_id_mut(&mut self.patients, id, |p| p.patient_id)
            .ok_or(HospitalError::PatientNotFound)?
            .status = PatientStatus::Inactive;
        Ok(())
    }

    /// Every patient with the given status, e.g. all `Active` ones.
    pub fn patients_by_status(&self, status: PatientStatus) -> Vec<&Patient> {
        self.patients
            .iter()
            .filter(|p| p.status == status)
            .collect()
    }
}
