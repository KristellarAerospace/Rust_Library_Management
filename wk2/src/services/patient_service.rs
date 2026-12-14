use super::find_by_id;
use crate::errors::HospitalError;
use crate::models::{Patient, PatientStatus};
use crate::traits::Validatable;

#[derive(Debug, Default)]
pub struct PatientService {
    patients: Vec<Patient>,
}

impl PatientService {
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes ownership of the patient and stores it.
    pub fn register(&mut self, mut patient: Patient) -> Result<(), HospitalError> {
        if self.find(patient.patient_id).is_some() {
            return Err(HospitalError::DuplicatePatientId(patient.patient_id));
        }
        patient.name = patient.name.trim().to_string();
        patient.phone = patient.phone.trim().to_string();
        patient.validate().map_err(HospitalError::Validation)?;
        self.patients.push(patient);
        Ok(())
    }

    pub fn all(&self) -> &[Patient] {
        &self.patients
    }

    pub fn find(&self, id: u32) -> Option<&Patient> {
        find_by_id(&self.patients, id, |p| p.patient_id)
    }

    /// Case-insensitive partial match on the name.
    pub fn search_by_name(&self, query: &str) -> Vec<&Patient> {
        let query = query.trim().to_lowercase();
        self.patients
            .iter()
            .filter(|p| p.name.to_lowercase().contains(&query))
            .collect()
    }

    pub fn by_status(&self, status: PatientStatus) -> Vec<&Patient> {
        self.patients
            .iter()
            .filter(|p| p.status == status)
            .collect()
    }

    pub fn sorted_by_name(&self) -> Vec<&Patient> {
        let mut sorted: Vec<&Patient> = self.patients.iter().collect();
        sorted.sort_by_key(|p| p.name.to_lowercase());
        sorted
    }

    /// Replaces the details of the patient with the same ID. The status is
    /// kept; use [`set_status`](Self::set_status) to change it. Nothing changes
    /// if the new details are invalid.
    pub fn update(&mut self, mut changes: Patient) -> Result<(), HospitalError> {
        let patient = self.find_mut(changes.patient_id)?;
        changes.name = changes.name.trim().to_string();
        changes.phone = changes.phone.trim().to_string();
        changes.status = patient.status;
        changes.validate().map_err(HospitalError::Validation)?;
        *patient = changes;
        Ok(())
    }

    /// Activates or deactivates a patient. Records are never deleted, so
    /// appointment history stays complete.
    pub fn set_status(&mut self, id: u32, status: PatientStatus) -> Result<(), HospitalError> {
        self.find_mut(id)?.status = status;
        Ok(())
    }

    fn find_mut(&mut self, id: u32) -> Result<&mut Patient, HospitalError> {
        self.patients
            .iter_mut()
            .find(|p| p.patient_id == id)
            .ok_or(HospitalError::PatientNotFound)
    }
}
