use crate::errors::HospitalError;
use crate::models::Doctor;
use crate::traits::{find_by_id, find_by_id_mut, DisplayInfo, Validatable};

/// Manages doctor onboarding, specialization search, profile updates, and availability.
#[derive(Debug, Default, Clone)]
pub struct DoctorService {
    doctors: Vec<Doctor>,
}

impl DoctorService {
    /// Creates an empty `DoctorService`.
    pub fn new() -> Self {
        Self {
            doctors: Vec::new(),
        }
    }

    /// Creates a `DoctorService` preloaded with existing doctor records.
    pub fn with_doctors(doctors: Vec<Doctor>) -> Self {
        Self { doctors }
    }

    /// Adds a new doctor after validating fields and checking ID uniqueness.
    pub fn add_doctor(&mut self, mut doctor: Doctor) -> Result<(), HospitalError> {
        doctor.name = doctor.name.trim().to_string();
        doctor.specialization = doctor.specialization.trim().to_string();
        doctor
            .validate()
            .map_err(HospitalError::ValidationError)?;

        if find_by_id(&self.doctors, doctor.doctor_id, |d| d.doctor_id).is_some() {
            return Err(HospitalError::DuplicateDoctorId(doctor.doctor_id));
        }

        self.doctors.push(doctor);
        Ok(())
    }

    /// Returns a slice of all registered doctors.
    pub fn get_all_doctors(&self) -> &[Doctor] {
        &self.doctors
    }

    /// Displays all registered doctors to stdout.
    pub fn display_all_doctors(&self) {
        if self.doctors.is_empty() {
            println!("No doctors registered.");
            return;
        }
        println!("\n--- All Registered Doctors ({}) ---", self.doctors.len());
        for doctor in &self.doctors {
            doctor.display_info();
        }
    }

    /// Searches for a doctor by unique `doctor_id`.
    pub fn find_by_id(&self, id: u32) -> Option<&Doctor> {
        find_by_id(&self.doctors, id, |d| d.doctor_id)
    }

    /// Searches for doctors matching a specialization (case-insensitive substring match).
    pub fn search_by_specialization(&self, specialization: &str) -> Vec<&Doctor> {
        let needle = specialization.trim().to_ascii_lowercase();
        if needle.is_empty() {
            return Vec::new();
        }
        self.doctors
            .iter()
            .filter(|d| d.specialization.to_ascii_lowercase().contains(&needle))
            .collect()
    }

    /// Displays all doctors matching the requested specialization.
    pub fn display_doctors_by_specialization(&self, specialization: &str) {
        let matches = self.search_by_specialization(specialization);
        println!(
            "\n--- Doctors in '{}' ({}) ---",
            specialization.trim(),
            matches.len()
        );
        if matches.is_empty() {
            println!("No doctors found for this specialization.");
        } else {
            for doctor in matches {
                doctor.display_info();
            }
        }
    }

    /// Updates non-`None` profile fields for an existing doctor after validation.
    pub fn update_doctor(
        &mut self,
        id: u32,
        name: Option<String>,
        specialization: Option<String>,
        consultation_fee: Option<f64>,
    ) -> Result<(), HospitalError> {
        let doctor = find_by_id_mut(&mut self.doctors, id, |d| d.doctor_id)
            .ok_or(HospitalError::DoctorNotFound)?;

        let mut candidate = doctor.clone();
        if let Some(new_name) = name {
            candidate.name = new_name.trim().to_string();
        }
        if let Some(new_spec) = specialization {
            candidate.specialization = new_spec.trim().to_string();
        }
        if let Some(new_fee) = consultation_fee {
            candidate.consultation_fee = new_fee;
        }

        candidate
            .validate()
            .map_err(HospitalError::ValidationError)?;
        *doctor = candidate;
        Ok(())
    }

    /// Changes a doctor's availability flag.
    pub fn set_availability(&mut self, id: u32, availability: bool) -> Result<(), HospitalError> {
        let doctor = find_by_id_mut(&mut self.doctors, id, |d| d.doctor_id)
            .ok_or(HospitalError::DoctorNotFound)?;
        doctor.availability = availability;
        Ok(())
    }
}
