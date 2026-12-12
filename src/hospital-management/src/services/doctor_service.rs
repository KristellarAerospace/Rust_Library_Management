use crate::errors::HospitalError;
use crate::models::doctor::Doctor;
use crate::storage::{Hospital, find_by_id};
use crate::traits::Validatable;

impl Hospital {
    pub fn add_doctor(&mut self, doctor: Doctor) -> Result<(), HospitalError> {
        doctor.validate().map_err(HospitalError::InvalidInput)?;
        if self.search_doctor(doctor.doctor_id).is_some() {
            return Err(HospitalError::DuplicateId);
        }
        self.doctors.push(doctor);
        Ok(())
    }

    pub fn search_doctor(&self, id: u32) -> Option<&Doctor> {
        find_by_id(&self.doctors, id, |d| d.doctor_id)
    }

    pub fn doctors_by_specialization(&self, specialization: &str) -> Vec<&Doctor> {
        self.doctors.iter().filter(|d| d.specialization.eq_ignore_ascii_case(specialization)).collect()
    }

    pub fn update_doctor(&mut self, doctor: Doctor) -> Result<(), HospitalError> {
        doctor.validate().map_err(HospitalError::InvalidInput)?;
        for d in &mut self.doctors {
            if d.doctor_id == doctor.doctor_id {
                d.name = doctor.name;
                d.specialization = doctor.specialization;
                d.consultation_fee = doctor.consultation_fee;
                return Ok(());
            }
        }
        Err(HospitalError::DoctorNotFound)
    }

    pub fn change_availability(&mut self, id: u32, available: bool) -> Result<(), HospitalError> {
        for d in &mut self.doctors {
            if d.doctor_id == id {
                d.availability = available;
                return Ok(());
            }
        }
        Err(HospitalError::DoctorNotFound)
    }
}
