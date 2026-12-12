use crate::errors::HospitalError;
use crate::models::patient::{Gender, Patient, PatientStatus};
use crate::storage::{InMemoryRepository, Repository};
use crate::traits::Validatable;

#[derive(Default)]
pub struct PatientUpdate {
    pub name: Option<String>,
    pub age: Option<u8>,
    pub phone: Option<String>,
    pub gender: Option<Gender>,
}

pub struct PatientService {
    repo: InMemoryRepository<Patient>,
}

impl PatientService {
    pub fn new() -> PatientService {
        PatientService {
            repo: InMemoryRepository::new(),
        }
    }

    pub fn register(&mut self, patient: Patient) -> Result<(), HospitalError> {
        patient.validate()?;
        self.repo
            .add(patient)
            .map_err(|rejected| HospitalError::DuplicatePatientId(rejected.patient_id))
    }

    pub fn all(&self) -> &[Patient] {
        self.repo.all()
    }

    pub fn find(&self, patient_id: u32) -> Option<&Patient> {
        self.repo.get(patient_id)
    }

    pub fn search_by_name(&self, query: &str) -> Vec<&Patient> {
        let query = query.trim().to_lowercase();
        self.repo
            .all()
            .iter()
            .filter(|patient| patient.name.to_lowercase().contains(&query))
            .collect()
    }

    pub fn update(&mut self, patient_id: u32, changes: PatientUpdate) -> Result<(), HospitalError> {
        let mut updated = self
            .repo
            .get(patient_id)
            .ok_or(HospitalError::PatientNotFound(patient_id))?
            .clone();

        if let Some(name) = changes.name {
            updated.name = name.trim().to_string();
        }
        if let Some(age) = changes.age {
            updated.age = age;
        }
        if let Some(phone) = changes.phone {
            updated.phone = phone.trim().to_string();
        }
        if let Some(gender) = changes.gender {
            updated.gender = gender;
        }
        updated.validate()?;

        match self.repo.get_mut(patient_id) {
            Some(slot) => {
                *slot = updated;
                Ok(())
            }
            None => Err(HospitalError::PatientNotFound(patient_id)),
        }
    }

    pub fn deactivate(&mut self, patient_id: u32) -> Result<(), HospitalError> {
        let patient = self
            .repo
            .get_mut(patient_id)
            .ok_or(HospitalError::PatientNotFound(patient_id))?;
        if !patient.is_active() {
            return Err(HospitalError::PatientAlreadyInactive(patient_id));
        }
        patient.status = PatientStatus::Inactive;
        Ok(())
    }

    pub fn with_status(&self, status: PatientStatus) -> Vec<&Patient> {
        self.repo
            .all()
            .iter()
            .filter(|patient| patient.status == status)
            .collect()
    }

    pub fn names(&self) -> Vec<String> {
        self.repo
            .all()
            .iter()
            .map(|patient| patient.name.clone())
            .collect()
    }
}

impl Default for PatientService {
    fn default() -> Self {
        PatientService::new()
    }
}
