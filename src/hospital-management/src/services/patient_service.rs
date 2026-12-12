use crate::errors::HospitalError;
use crate::models::patient::{Patient, PatientStatus};
use crate::storage::{Hospital, find_by_id};
use crate::traits::Validatable;

impl Hospital {
    pub fn register_patient(&mut self, mut patient: Patient) -> Result<(), HospitalError> {
        patient.validate().map_err(HospitalError::InvalidInput)?;
        if self.search_patient(patient.patient_id).is_some() {
            return Err(HospitalError::DuplicateId);
        }
        patient.status = PatientStatus::Active;
        self.patients.push(patient);
        Ok(())
    }

    pub fn search_patient(&self, id: u32) -> Option<&Patient> {
        find_by_id(&self.patients, id, |p| p.patient_id)
    }

    pub fn search_patient_name(&self, name: &str) -> Vec<&Patient> {
        self.patients.iter().filter(|p| p.name.to_lowercase().contains(name.to_lowercase().as_str())).collect()
    }

    pub fn update_patient(&mut self, patient: Patient) -> Result<(), HospitalError> {
        patient.validate().map_err(HospitalError::InvalidInput)?;
        for p in &mut self.patients {
            if p.patient_id == patient.patient_id {
                p.name = patient.name;
                p.age = patient.age;
                p.phone = patient.phone;
                p.gender = patient.gender;
                return Ok(());
            }
        }
        Err(HospitalError::PatientNotFound)
    }

    pub fn deactivate_patient(&mut self, id: u32) -> Result<(), HospitalError> {
        for p in &mut self.patients {
            if p.patient_id == id {
                p.status = PatientStatus::Inactive;
                return Ok(());
            }
        }
        Err(HospitalError::PatientNotFound)
    }

    pub fn patients_by_status(&self, status: PatientStatus) -> Vec<&Patient> {
        self.patients.iter().filter(|p| p.status == status).collect()
    }
}
