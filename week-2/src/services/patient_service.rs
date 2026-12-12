use crate::errors::{HospitalError, HospitalResult};
use crate::models::patient::{Gender, Patient};
use crate::traits::{find_by_id, find_by_id_mut, Validatable, DisplayInfo};
use crate::storage;

pub struct PatientService {
    patients: Vec<Patient>,
}

impl PatientService {
    pub fn new() -> Self {
        let patients = storage::load_patients().unwrap_or_default();
        Self { patients }
    }

    pub fn register_patient(
        &mut self,
        patient_id: u32,
        name: String,
        age: u8,
        phone: String,
        gender: Gender,
    ) -> HospitalResult<&Patient> {
        if find_by_id(&self.patients, patient_id, |p| p.patient_id).is_some() {
            return Err(HospitalError::DuplicatePatientId);
        }

        let patient = Patient::new(patient_id, name, age, phone, gender);
        patient.validate()?;
        self.patients.push(patient);
        storage::save_patients(&self.patients)?;
        Ok(self.patients.last().unwrap())
    }

    pub fn get_all_patients(&self) -> &[Patient] {
        &self.patients
    }

    pub fn find_patient_by_id(&self, patient_id: u32) -> Option<&Patient> {
        find_by_id(&self.patients, patient_id, |p| p.patient_id)
    }

    pub fn find_patient_by_id_mut(&mut self, patient_id: u32) -> Option<&mut Patient> {
        find_by_id_mut(&mut self.patients, patient_id, |p| p.patient_id)
    }

    pub fn search_patients_by_name(&self, name: &str) -> Vec<&Patient> {
        self.patients
            .iter()
            .filter(|p| p.name.to_lowercase().contains(&name.to_lowercase()))
            .collect()
    }

    pub fn update_patient(
        &mut self,
        patient_id: u32,
        name: Option<String>,
        age: Option<u8>,
        phone: Option<String>,
        gender: Option<Gender>,
    ) -> HospitalResult<&Patient> {
        let patient = self.find_patient_by_id_mut(patient_id).ok_or(HospitalError::PatientNotFound)?;
        patient.update_details(name, age, phone, gender);
        patient.validate()?;
        let patient_ref = patient as *const Patient;
        storage::save_patients(&self.patients)?;
        Ok(unsafe { &*patient_ref })
    }

    pub fn deactivate_patient(&mut self, patient_id: u32) -> HospitalResult<&Patient> {
        let patient = self.find_patient_by_id_mut(patient_id).ok_or(HospitalError::PatientNotFound)?;
        patient.deactivate();
        let patient_ref = patient as *const Patient;
        storage::save_patients(&self.patients)?;
        Ok(unsafe { &*patient_ref })
    }

    pub fn activate_patient(&mut self, patient_id: u32) -> HospitalResult<&Patient> {
        let patient = self.find_patient_by_id_mut(patient_id).ok_or(HospitalError::PatientNotFound)?;
        patient.activate();
        let patient_ref = patient as *const Patient;
        storage::save_patients(&self.patients)?;
        Ok(unsafe { &*patient_ref })
    }

    pub fn get_active_patients(&self) -> Vec<&Patient> {
        self.patients.iter().filter(|p| p.is_active()).collect()
    }

    pub fn get_inactive_patients(&self) -> Vec<&Patient> {
        self.patients.iter().filter(|p| !p.is_active()).collect()
    }

    pub fn display_all_patients(&self) {
        if self.patients.is_empty() {
            println!("No patients registered.");
            return;
        }
        println!("\n--- All Patients ---");
        for patient in &self.patients {
            patient.display_info();
        }
    }

    pub fn display_active_patients(&self) {
        let active = self.get_active_patients();
        if active.is_empty() {
            println!("No active patients.");
            return;
        }
        println!("\n--- Active Patients ---");
        for patient in active {
            patient.display_info();
        }
    }

    pub fn display_inactive_patients(&self) {
        let inactive = self.get_inactive_patients();
        if inactive.is_empty() {
            println!("No inactive patients.");
            return;
        }
        println!("\n--- Inactive Patients ---");
        for patient in inactive {
            patient.display_info();
        }
    }

    pub fn save(&self) -> HospitalResult<()> {
        storage::save_patients(&self.patients)
    }
}

impl Default for PatientService {
    fn default() -> Self {
        Self::new()
    }
}