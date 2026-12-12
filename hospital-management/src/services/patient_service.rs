use crate::{errors::HospitalError, models::{Gender, Patient, PatientStatus}, storage::Hospital, traits::Validatable};
use super::find_by_id;

impl Hospital {
    pub fn register_patient(&mut self, patient: Patient) -> Result<(), HospitalError> {
        patient.validate()?;
        if find_by_id(&self.patients, patient.patient_id, |p| p.patient_id).is_some() { return Err(HospitalError::DuplicatePatientId); }
        self.patients.push(patient);
        Ok(())
    }

    pub fn get_patient(&self, id: u32) -> Option<&Patient> { find_by_id(&self.patients, id, |p| p.patient_id) }

    pub fn search_patients_by_name(&self, name: &str) -> Vec<&Patient> {
        self.patients.iter().filter(|p| p.name.to_lowercase().contains(&name.to_lowercase())).collect()
    }

    pub fn update_patient(&mut self, id: u32, name: String, age: u8, phone: String, gender: Gender) -> Result<(), HospitalError> {
        let patient = self.patients.iter_mut().find(|p| p.patient_id == id).ok_or(HospitalError::PatientNotFound)?;
        let updated = Patient { patient_id: id, name, age, phone, gender, status: patient.status.clone() };
        updated.validate()?;
        *patient = updated;
        Ok(())
    }

    pub fn deactivate_patient(&mut self, id: u32) -> Result<(), HospitalError> {
        let patient = self.patients.iter_mut().find(|p| p.patient_id == id).ok_or(HospitalError::PatientNotFound)?;
        patient.status = PatientStatus::Inactive;
        Ok(())
    }

    pub fn active_patients(&self) -> Vec<&Patient> { self.patients.iter().filter(|p| p.status == PatientStatus::Active).collect() }
    pub fn inactive_patients(&self) -> Vec<&Patient> { self.patients.iter().filter(|p| p.status == PatientStatus::Inactive).collect() }
}
