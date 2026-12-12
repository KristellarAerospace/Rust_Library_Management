
use crate::errors::HospitalError;
use crate::models::doctor::Doctor;
use crate::traits::Validatable;

pub struct DoctorService {
    doctors: Vec<Doctor>,
}

impl DoctorService {
    pub fn new() -> Self {
        DoctorService {
            doctors: Vec::new(),
        }
    }

    pub fn add_doctor(
        &mut self,
        doctor: Doctor,
    ) -> Result<(), HospitalError> {
        if self.doctors.iter().any(|d| d.doctor_id == doctor.doctor_id) {
            return Err(HospitalError::DuplicateDoctorId);
        }

        doctor.validate()
            .map_err(|_| HospitalError::InvalidDoctor)?;

        self.doctors.push(doctor);
        Ok(())
    }

    pub fn display_doctors(&self) {
        if self.doctors.is_empty() {
            println!("No doctors registered.");
            return;
        }

        for doctor in &self.doctors {
            println!("{:?}", doctor);
        }
    }

    pub fn find_doctor_by_id(&self, id: u32) -> Option<&Doctor> {
        self.doctors.iter().find(|d| d.doctor_id == id)
    }

    pub fn find_by_specialization(
        &self,
        specialization: &str,
    ) -> Vec<&Doctor> {
        self.doctors
            .iter()
            .filter(|d| {
                d.specialization.to_lowercase()
                    == specialization.to_lowercase()
            })
            .collect()
    }

    pub fn update_doctor(
        &mut self,
        id: u32,
        new_name: String,
        new_specialization: String,
        new_fee: f64,
    ) -> Result<(), HospitalError> {
        let doctor = self.doctors
            .iter_mut()
            .find(|d| d.doctor_id == id);

        match doctor {
            Some(d) => {
                d.name = new_name;
                d.specialization = new_specialization;
                d.consultation_fee = new_fee;
                Ok(())
            }
            None => Err(HospitalError::DoctorNotFound),
        }
    }

    pub fn change_availability(
        &mut self,
        id: u32,
        availability: bool,
    ) -> Result<(), HospitalError> {
        let doctor = self.doctors
            .iter_mut()
            .find(|d| d.doctor_id == id);

        match doctor {
            Some(d) => {
                d.availability = availability;
                Ok(())
            }
            None => Err(HospitalError::DoctorNotFound),
        }
    }

    pub fn all_doctors(&self) -> &[Doctor] {
        &self.doctors
    }
}
