use crate::{errors::HospitalError, models::Doctor, storage::Hospital, traits::Validatable};
use super::find_by_id;

impl Hospital {
    pub fn add_doctor(&mut self, doctor: Doctor) -> Result<(), HospitalError> {
        doctor.validate()?;
        if find_by_id(&self.doctors, doctor.doctor_id, |d| d.doctor_id).is_some() { return Err(HospitalError::DuplicateDoctorId); }
        self.doctors.push(doctor);
        Ok(())
    }

    pub fn get_doctor(&self, id: u32) -> Option<&Doctor> { find_by_id(&self.doctors, id, |d| d.doctor_id) }

    pub fn doctors_by_specialization(&self, specialization: &str) -> Vec<&Doctor> {
        self.doctors.iter().filter(|d| d.specialization.eq_ignore_ascii_case(specialization)).collect()
    }

    pub fn search_doctors(&self, term: &str) -> Vec<&Doctor> {
        self.doctors.iter().filter(|d| d.specialization.to_lowercase().contains(&term.to_lowercase()) || d.name.to_lowercase().contains(&term.to_lowercase())).collect()
    }

    pub fn update_doctor(&mut self, id: u32, name: String, specialization: String, fee: f64) -> Result<(), HospitalError> {
        let doctor = self.doctors.iter_mut().find(|d| d.doctor_id == id).ok_or(HospitalError::DoctorNotFound)?;
        let updated = Doctor { doctor_id: id, name, specialization, consultation_fee: fee, availability: doctor.availability };
        updated.validate()?;
        *doctor = updated;
        Ok(())
    }

    pub fn set_doctor_availability(&mut self, id: u32, available: bool) -> Result<(), HospitalError> {
        let doctor = self.doctors.iter_mut().find(|d| d.doctor_id == id).ok_or(HospitalError::DoctorNotFound)?;
        doctor.availability = available;
        Ok(())
    }
}
