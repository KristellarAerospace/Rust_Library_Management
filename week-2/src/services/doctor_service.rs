use crate::errors::{HospitalError, HospitalResult};
use crate::models::Doctor;
use crate::traits::{find_by_id, find_by_id_mut, Validatable, DisplayInfo};
use crate::storage;

pub struct DoctorService {
    doctors: Vec<Doctor>,
}

impl DoctorService {
    pub fn new() -> Self {
        let doctors = storage::load_doctors().unwrap_or_default();
        Self { doctors }
    }

    pub fn add_doctor(
        &mut self,
        doctor_id: u32,
        name: String,
        specialization: String,
        consultation_fee: f64,
    ) -> HospitalResult<&Doctor> {
        if find_by_id(&self.doctors, doctor_id, |d| d.doctor_id).is_some() {
            return Err(HospitalError::DuplicateDoctorId);
        }

        let doctor = Doctor::new(doctor_id, name, specialization, consultation_fee);
        doctor.validate()?;
        self.doctors.push(doctor);
        storage::save_doctors(&self.doctors)?;
        Ok(self.doctors.last().unwrap())
    }

    pub fn get_all_doctors(&self) -> &[Doctor] {
        &self.doctors
    }

    pub fn find_doctor_by_id(&self, doctor_id: u32) -> Option<&Doctor> {
        find_by_id(&self.doctors, doctor_id, |d| d.doctor_id)
    }

    pub fn find_doctor_by_id_mut(&mut self, doctor_id: u32) -> Option<&mut Doctor> {
        find_by_id_mut(&mut self.doctors, doctor_id, |d| d.doctor_id)
    }

    pub fn search_doctors_by_specialization(&self, specialization: &str) -> Vec<&Doctor> {
        self.doctors
            .iter()
            .filter(|d| d.specialization.to_lowercase().contains(&specialization.to_lowercase()))
            .collect()
    }

    pub fn update_doctor(
        &mut self,
        doctor_id: u32,
        name: Option<String>,
        specialization: Option<String>,
        consultation_fee: Option<f64>,
    ) -> HospitalResult<&Doctor> {
        let doctor = self.find_doctor_by_id_mut(doctor_id).ok_or(HospitalError::DoctorNotFound)?;
        doctor.update_info(name, specialization, consultation_fee);
        doctor.validate()?;
        let doctor_ref = doctor as *const Doctor;
        storage::save_doctors(&self.doctors)?;
        Ok(unsafe { &*doctor_ref })
    }

    pub fn set_doctor_availability(&mut self, doctor_id: u32, available: bool) -> HospitalResult<&Doctor> {
        let doctor = self.find_doctor_by_id_mut(doctor_id).ok_or(HospitalError::DoctorNotFound)?;
        doctor.set_availability(available);
        let doctor_ref = doctor as *const Doctor;
        storage::save_doctors(&self.doctors)?;
        Ok(unsafe { &*doctor_ref })
    }

    pub fn get_available_doctors(&self) -> Vec<&Doctor> {
        self.doctors.iter().filter(|d| d.is_available()).collect()
    }

    pub fn display_all_doctors(&self) {
        if self.doctors.is_empty() {
            println!("No doctors registered.");
            return;
        }
        println!("\n--- All Doctors ---");
        for doctor in &self.doctors {
            doctor.display_info();
        }
    }

    pub fn display_doctors_by_specialization(&self, specialization: &str) {
        let doctors = self.search_doctors_by_specialization(specialization);
        if doctors.is_empty() {
            println!("No doctors found with specialization: {}", specialization);
            return;
        }
        println!("\n--- Doctors in {} ---", specialization);
        for doctor in doctors {
            doctor.display_info();
        }
    }

    pub fn save(&self) -> HospitalResult<()> {
        storage::save_doctors(&self.doctors)
    }
}

impl Default for DoctorService {
    fn default() -> Self {
        Self::new()
    }
}