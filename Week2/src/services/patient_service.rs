
use crate::errors::HospitalError;
use crate::models::{Gender, Patient, PatientStatus};
use crate::storage::{find_by_id, HospitalStorage};
use crate::traits::{DisplayInfo, Validatable};


pub struct PatientService;


impl PatientService {

    // 1. Register a new patient
    pub fn register_patient(
        storage: &mut HospitalStorage,
        patient: Patient,
    ) -> Result<(), HospitalError> {

        // Validate patient details
        patient.validate().map_err(HospitalError::InvalidInput)?;

        // Check for duplicate patient ID
        if find_by_id(
            &storage.patients,
            patient.patient_id,
            |p| p.patient_id,
        ).is_some() {
            return Err(HospitalError::DuplicatePatientId);
        }

        // Store the patient
        storage.patients.push(patient);

        Ok(())
    }


    // 2. Display all patients
    pub fn display_all_patients(storage: &HospitalStorage) {

        if storage.patients.is_empty() {
            println!("No patients registered.");
            return;
        }

        println!("\n========== ALL PATIENTS ==========");

        for patient in &storage.patients {
            patient.display_info();
        }
    }


    // 3. Search patient by ID
    pub fn search_patient_by_id(
        storage: &HospitalStorage,
        patient_id: u32,
    ) -> Option<&Patient> {

        find_by_id(
            &storage.patients,
            patient_id,
            |p| p.patient_id,
        )
    }


    // 4. Search patients by name
    pub fn search_patient_by_name<'a>(
        storage: &'a HospitalStorage,
        name: &str,
    ) -> Vec<&'a Patient> {

        let search_name = name.trim().to_lowercase();

        storage.patients
            .iter()
            .filter(|patient| {
                patient.name.to_lowercase().contains(&search_name)
            })
            .collect()
    }


    // 5. Update patient details
    pub fn update_patient(
        storage: &mut HospitalStorage,
        patient_id: u32,
        new_name: String,
        new_age: u8,
        new_phone: String,
        new_gender: Gender,
    ) -> Result<(), HospitalError> {

        // Find patient position
        let position = storage.patients
            .iter()
            .position(|p| p.patient_id == patient_id)
            .ok_or(HospitalError::PatientNotFound)?;

        // Clone existing patient
        let mut updated_patient = storage.patients[position].clone();

        // Update details
        updated_patient.name = new_name;
        updated_patient.age = new_age;
        updated_patient.phone = new_phone;
        updated_patient.gender = new_gender;

        // Validate updated details before saving
        updated_patient
            .validate()
            .map_err(HospitalError::InvalidInput)?;

        // Save updated patient
        storage.patients[position] = updated_patient;

        Ok(())
    }


    // 6. Deactivate a patient
    pub fn deactivate_patient(
        storage: &mut HospitalStorage,
        patient_id: u32,
    ) -> Result<(), HospitalError> {

        let patient = storage.patients
            .iter_mut()
            .find(|p| p.patient_id == patient_id)
            .ok_or(HospitalError::PatientNotFound)?;

        patient.status = PatientStatus::Inactive;

        Ok(())
    }


    // 7. Display active patients
    pub fn display_active_patients(storage: &HospitalStorage) {

        let active_patients: Vec<&Patient> = storage.patients
            .iter()
            .filter(|p| p.status == PatientStatus::Active)
            .collect();

        if active_patients.is_empty() {
            println!("No active patients found.");
            return;
        }

        println!("\n========== ACTIVE PATIENTS ==========");

        for patient in active_patients {
            patient.display_info();
        }
    }


    // 8. Display inactive patients
    pub fn display_inactive_patients(storage: &HospitalStorage) {

        let inactive_patients: Vec<&Patient> = storage.patients
            .iter()
            .filter(|p| p.status == PatientStatus::Inactive)
            .collect();

        if inactive_patients.is_empty() {
            println!("No inactive patients found.");
            return;
        }

        println!("\n========== INACTIVE PATIENTS ==========");

        for patient in inactive_patients {
            patient.display_info();
        }
    }


    // 9. Find all active patients and return them
    pub fn find_active_patients(
        storage: &HospitalStorage,
    ) -> Vec<&Patient> {

        storage.patients
            .iter()
            .filter(|p| p.status == PatientStatus::Active)
            .collect()
    }
}
