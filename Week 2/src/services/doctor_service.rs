use crate::errors::HospitalError;
use crate::models::doctor::Doctor;
use crate::storage::{InMemoryRepository, Repository};
use crate::traits::Validatable;

#[derive(Default)]
pub struct DoctorUpdate {
    pub name: Option<String>,
    pub specialization: Option<String>,
    pub consultation_fee: Option<f64>,
}

pub struct DoctorService {
    repo: InMemoryRepository<Doctor>,
}

impl DoctorService {
    pub fn new() -> DoctorService {
        DoctorService {
            repo: InMemoryRepository::new(),
        }
    }

    pub fn add(&mut self, doctor: Doctor) -> Result<(), HospitalError> {
        doctor.validate()?;
        self.repo
            .add(doctor)
            .map_err(|rejected| HospitalError::DuplicateDoctorId(rejected.doctor_id))
    }

    pub fn all(&self) -> &[Doctor] {
        self.repo.all()
    }

    pub fn find(&self, doctor_id: u32) -> Option<&Doctor> {
        self.repo.get(doctor_id)
    }

    pub fn search_by_specialization(&self, query: &str) -> Vec<&Doctor> {
        let query = query.trim().to_lowercase();
        self.repo
            .all()
            .iter()
            .filter(|doctor| doctor.specialization.to_lowercase().contains(&query))
            .collect()
    }

    pub fn list_by_specialization(&self, specialization: &str) -> Vec<&Doctor> {
        self.repo
            .all()
            .iter()
            .filter(|doctor| doctor.specialization.eq_ignore_ascii_case(specialization.trim()))
            .collect()
    }

    pub fn specializations(&self) -> Vec<String> {
        let mut list: Vec<String> = self
            .repo
            .all()
            .iter()
            .map(|doctor| doctor.specialization.clone())
            .collect();
        list.sort_by_key(|name| name.to_lowercase());
        list.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
        list
    }

    pub fn update(&mut self, doctor_id: u32, changes: DoctorUpdate) -> Result<(), HospitalError> {
        let mut updated = self
            .repo
            .get(doctor_id)
            .ok_or(HospitalError::DoctorNotFound(doctor_id))?
            .clone();

        if let Some(name) = changes.name {
            updated.name = name.trim().to_string();
        }
        if let Some(specialization) = changes.specialization {
            updated.specialization = specialization.trim().to_string();
        }
        if let Some(fee) = changes.consultation_fee {
            updated.consultation_fee = fee;
        }
        updated.validate()?;

        match self.repo.get_mut(doctor_id) {
            Some(slot) => {
                *slot = updated;
                Ok(())
            }
            None => Err(HospitalError::DoctorNotFound(doctor_id)),
        }
    }

    pub fn set_availability(&mut self, doctor_id: u32, available: bool) -> Result<(), HospitalError> {
        let doctor = self
            .repo
            .get_mut(doctor_id)
            .ok_or(HospitalError::DoctorNotFound(doctor_id))?;
        doctor.availability = available;
        Ok(())
    }
}

impl Default for DoctorService {
    fn default() -> Self {
        DoctorService::new()
    }
}
