
use crate::errors::HospitalError;
use crate::models::patient::{Patient, PatientStatus};
use crate::traits::Validatable;

pub struct PatientService {
    patients: Vec<Patient>,
}

impl PatientService {
    pub fn new() -> Self {
        PatientService {
            patients: Vec::new(),
        }
    }

    pub fn add_patient(
        &mut self,
        patient: Patient,
    ) -> Result<(), HospitalError> {
        if self.patients.iter().any(|p| p.patient_id == patient.patient_id) {
            return Err(HospitalError::DuplicatePatientId);
        }

        patient.validate()
            .map_err(|_| HospitalError::InvalidPatient)?;

        self.patients.push(patient);
        Ok(())
    }

    pub fn display_patients(&self) {
        if self.patients.is_empty() {
            println!("No patients registered.");
            return;
        }

        for patient in &self.patients {
            println!("{:?}", patient);
        }
    }

    pub fn find_patient_by_id(&self, id: u32) -> Option<&Patient> {
        self.patients.iter().find(|p| p.patient_id == id)
    }

    pub fn find_patient_by_name(&self, name: &str) -> Vec<&Patient> {
        self.patients
            .iter()
            .filter(|p| p.name.to_lowercase().contains(&name.to_lowercase()))
            .collect()
    }

    pub fn active_patients(&self) -> Vec<&Patient> {
        self.patients
            .iter()
            .filter(|p| p.status == PatientStatus::Active)
            .collect()
    }

    pub fn inactive_patients(&self) -> Vec<&Patient> {
        self.patients
            .iter()
            .filter(|p| p.status == PatientStatus::Inactive)
            .collect()
    }

    pub fn deactivate_patient(
        &mut self,
        id: u32,
    ) -> Result<(), HospitalError> {
        let patient = self.patients
            .iter_mut()
            .find(|p| p.patient_id == id);

        match patient {
            Some(p) => {
                p.status = PatientStatus::Inactive;
                Ok(())
            }
            None => Err(HospitalError::PatientNotFound),
        }
    }

    pub fn update_patient(
        &mut self,
        id: u32,
        new_name: String,
        new_age: u8,
        new_phone: String,
    ) -> Result<(), HospitalError> {
        let patient = self.patients
            .iter_mut()
            .find(|p| p.patient_id == id);

        match patient {
            Some(p) => {
                p.name = new_name;
                p.age = new_age;
                p.phone = new_phone;
                Ok(())
            }
            None => Err(HospitalError::PatientNotFound),
        }
    }

    pub fn all_patients(&self) -> &[Patient] {
        &self.patients
    }
}
