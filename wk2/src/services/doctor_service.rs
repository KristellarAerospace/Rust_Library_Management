use super::find_by_id;
use crate::errors::HospitalError;
use crate::models::Doctor;
use crate::traits::Validatable;

#[derive(Debug, Default)]
pub struct DoctorService {
    doctors: Vec<Doctor>,
}

impl DoctorService {
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes ownership of the doctor and stores it.
    pub fn add(&mut self, mut doctor: Doctor) -> Result<(), HospitalError> {
        if self.find(doctor.doctor_id).is_some() {
            return Err(HospitalError::DuplicateDoctorId(doctor.doctor_id));
        }
        doctor.name = doctor.name.trim().to_string();
        doctor.specialization = doctor.specialization.trim().to_string();
        doctor.validate().map_err(HospitalError::Validation)?;
        self.doctors.push(doctor);
        Ok(())
    }

    pub fn all(&self) -> &[Doctor] {
        &self.doctors
    }

    pub fn find(&self, id: u32) -> Option<&Doctor> {
        find_by_id(&self.doctors, id, |d| d.doctor_id)
    }

    /// Case-insensitive match on the whole specialization.
    pub fn by_specialization(&self, specialization: &str) -> Vec<&Doctor> {
        let wanted = specialization.trim().to_lowercase();
        self.doctors
            .iter()
            .filter(|d| d.specialization.to_lowercase() == wanted)
            .collect()
    }

    /// Replaces the details of the doctor with the same ID. Availability is
    /// kept; use [`set_availability`](Self::set_availability) to change it.
    /// Nothing changes if the new details are invalid.
    pub fn update(&mut self, mut changes: Doctor) -> Result<(), HospitalError> {
        let doctor = self.find_mut(changes.doctor_id)?;
        changes.name = changes.name.trim().to_string();
        changes.specialization = changes.specialization.trim().to_string();
        changes.availability = doctor.availability;
        changes.validate().map_err(HospitalError::Validation)?;
        *doctor = changes;
        Ok(())
    }

    pub fn set_availability(&mut self, id: u32, available: bool) -> Result<(), HospitalError> {
        self.find_mut(id)?.availability = available;
        Ok(())
    }

    fn find_mut(&mut self, id: u32) -> Result<&mut Doctor, HospitalError> {
        self.doctors
            .iter_mut()
            .find(|d| d.doctor_id == id)
            .ok_or(HospitalError::DoctorNotFound)
    }
}
