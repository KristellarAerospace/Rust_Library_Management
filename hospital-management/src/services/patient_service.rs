use crate::errors::HospitalError;
use crate::models::{Gender, Patient, PatientStatus};
use crate::traits::{find_by_id, find_by_id_mut, DisplayInfo, Validatable};

/// Manages registration, lookup, updates, and activation state of patients.
#[derive(Debug, Default, Clone)]
pub struct PatientService {
    patients: Vec<Patient>,
}

impl PatientService {
    /// Creates an empty `PatientService`.
    pub fn new() -> Self {
        Self {
            patients: Vec::new(),
        }
    }

    /// Creates a `PatientService` preloaded with existing patient records.
    pub fn with_patients(patients: Vec<Patient>) -> Self {
        Self { patients }
    }

    /// Registers a new patient after validating fields and checking ID uniqueness.
    pub fn register_patient(&mut self, mut patient: Patient) -> Result<(), HospitalError> {
        patient.name = patient.name.trim().to_string();
        patient.phone = patient.phone.trim().to_string();
        patient
            .validate()
            .map_err(HospitalError::ValidationError)?;

        if find_by_id(&self.patients, patient.patient_id, |p| p.patient_id).is_some() {
            return Err(HospitalError::DuplicatePatientId(patient.patient_id));
        }

        self.patients.push(patient);
        Ok(())
    }

    /// Returns a slice of all registered patients.
    pub fn get_all_patients(&self) -> &[Patient] {
        &self.patients
    }

    /// Displays all registered patients to stdout.
    pub fn display_all_patients(&self) {
        if self.patients.is_empty() {
            println!("No patients registered.");
            return;
        }
        println!("\n--- All Registered Patients ({}) ---", self.patients.len());
        for patient in &self.patients {
            patient.display_info();
        }
    }

    /// Searches for a patient by unique `patient_id`.
    pub fn find_by_id(&self, id: u32) -> Option<&Patient> {
        find_by_id(&self.patients, id, |p| p.patient_id)
    }

    /// Searches for patients whose names contain the given query (case-insensitive).
    pub fn search_by_name(&self, name_query: &str) -> Vec<&Patient> {
        let needle = name_query.trim().to_ascii_lowercase();
        if needle.is_empty() {
            return Vec::new();
        }
        self.patients
            .iter()
            .filter(|p| p.name.to_ascii_lowercase().contains(&needle))
            .collect()
    }

    /// Updates non-`None` details of an existing patient after validating the resulting state.
    pub fn update_patient(
        &mut self,
        id: u32,
        name: Option<String>,
        age: Option<u8>,
        phone: Option<String>,
        gender: Option<Gender>,
    ) -> Result<(), HospitalError> {
        let patient = find_by_id_mut(&mut self.patients, id, |p| p.patient_id)
            .ok_or(HospitalError::PatientNotFound)?;

        let mut candidate = patient.clone();
        if let Some(new_name) = name {
            candidate.name = new_name.trim().to_string();
        }
        if let Some(new_age) = age {
            candidate.age = new_age;
        }
        if let Some(new_phone) = phone {
            candidate.phone = new_phone.trim().to_string();
        }
        if let Some(new_gender) = gender {
            candidate.gender = new_gender;
        }

        candidate
            .validate()
            .map_err(HospitalError::ValidationError)?;
        *patient = candidate;
        Ok(())
    }

    /// Marks an existing patient as `Inactive`.
    pub fn deactivate_patient(&mut self, id: u32) -> Result<(), HospitalError> {
        let patient = find_by_id_mut(&mut self.patients, id, |p| p.patient_id)
            .ok_or(HospitalError::PatientNotFound)?;
        patient.status = PatientStatus::Inactive;
        Ok(())
    }

    /// Marks an existing patient as `Active`.
    pub fn activate_patient(&mut self, id: u32) -> Result<(), HospitalError> {
        let patient = find_by_id_mut(&mut self.patients, id, |p| p.patient_id)
            .ok_or(HospitalError::PatientNotFound)?;
        patient.status = PatientStatus::Active;
        Ok(())
    }

    /// Returns all patients with `PatientStatus::Active`.
    pub fn get_active_patients(&self) -> Vec<&Patient> {
        self.patients
            .iter()
            .filter(|p| p.status == PatientStatus::Active)
            .collect()
    }

    /// Returns all patients with `PatientStatus::Inactive`.
    pub fn get_inactive_patients(&self) -> Vec<&Patient> {
        self.patients
            .iter()
            .filter(|p| p.status == PatientStatus::Inactive)
            .collect()
    }

    /// Returns all patients sorted alphabetically by name (case-insensitive).
    pub fn get_patients_sorted_by_name(&self) -> Vec<&Patient> {
        let mut sorted: Vec<&Patient> = self.patients.iter().collect();
        sorted.sort_by(|a, b| {
            a.name
                .to_ascii_lowercase()
                .cmp(&b.name.to_ascii_lowercase())
                .then_with(|| a.patient_id.cmp(&b.patient_id))
        });
        sorted
    }

    /// Displays all active patients.
    pub fn display_active_patients(&self) {
        let active = self.get_active_patients();
        println!("\n--- Active Patients ({}) ---", active.len());
        if active.is_empty() {
            println!("No active patients found.");
        } else {
            for patient in active {
                patient.display_info();
            }
        }
    }

    /// Displays active and inactive patients grouped by status.
    pub fn display_active_and_inactive_patients(&self) {
        self.display_active_patients();
        let inactive = self.get_inactive_patients();
        println!("\n--- Inactive Patients ({}) ---", inactive.len());
        if inactive.is_empty() {
            println!("No inactive patients found.");
        } else {
            for patient in inactive {
                patient.display_info();
            }
        }
    }
}
