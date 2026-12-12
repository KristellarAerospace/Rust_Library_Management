
use crate::errors::HospitalError;
use crate::models::Doctor;
use crate::storage::{find_by_id, HospitalStorage};
use crate::traits::{Calculable, DisplayInfo, Validatable};


pub struct DoctorService;


impl DoctorService {

    // 1. Add a new doctor
    pub fn add_doctor(
        storage: &mut HospitalStorage,
        doctor: Doctor,
    ) -> Result<(), HospitalError> {

        // Validate doctor details
        doctor.validate().map_err(HospitalError::InvalidInput)?;

        // Check for duplicate doctor ID
        if find_by_id(
            &storage.doctors,
            doctor.doctor_id,
            |d| d.doctor_id,
        ).is_some() {
            return Err(HospitalError::DuplicateDoctorId);
        }

        // Add doctor to storage
        storage.doctors.push(doctor);

        Ok(())
    }


    // 2. Display all doctors
    pub fn display_all_doctors(storage: &HospitalStorage) {

        if storage.doctors.is_empty() {
            println!("No doctors registered.");
            return;
        }

        println!("\n========== ALL DOCTORS ==========");

        for doctor in &storage.doctors {
            doctor.display_info();
        }
    }


    // 3. Search doctor by ID
    pub fn search_doctor_by_id(
        storage: &HospitalStorage,
        doctor_id: u32,
    ) -> Option<&Doctor> {

        find_by_id(
            &storage.doctors,
            doctor_id,
            |d| d.doctor_id,
        )
    }


    // 4. Search doctors by specialization
    pub fn search_doctors_by_specialization<'a>(
        storage: &'a HospitalStorage,
        specialization: &str,
    ) -> Vec<&'a Doctor> {

        let search_specialization =
            specialization.trim().to_lowercase();

        storage.doctors
            .iter()
            .filter(|doctor| {
                doctor.specialization
                    .to_lowercase()
                    .contains(&search_specialization)
            })
            .collect()
    }


    // 5. Display doctors by specialization
    pub fn display_doctors_by_specialization(
        storage: &HospitalStorage,
        specialization: &str,
    ) {

        let doctors = Self::search_doctors_by_specialization(
            storage,
            specialization,
        );

        if doctors.is_empty() {
            println!(
                "No doctors found for specialization: {}",
                specialization
            );
            return;
        }

        println!(
            "\n========== DOCTORS: {} ==========",
            specialization
        );

        for doctor in doctors {
            doctor.display_info();
        }
    }


    // 6. Update doctor information
    pub fn update_doctor(
        storage: &mut HospitalStorage,
        doctor_id: u32,
        new_name: String,
        new_specialization: String,
        new_consultation_fee: f64,
    ) -> Result<(), HospitalError> {

        // Find doctor position
        let position = storage.doctors
            .iter()
            .position(|d| d.doctor_id == doctor_id)
            .ok_or(HospitalError::DoctorNotFound)?;

        // Clone existing doctor
        let mut updated_doctor = storage.doctors[position].clone();

        // Update details
        updated_doctor.name = new_name;
        updated_doctor.specialization = new_specialization;
        updated_doctor.consultation_fee = new_consultation_fee;

        // Validate before saving
        updated_doctor
            .validate()
            .map_err(HospitalError::InvalidInput)?;

        // Save updated doctor
        storage.doctors[position] = updated_doctor;

        Ok(())
    }


    // 7. Change doctor availability
    pub fn change_doctor_availability(
        storage: &mut HospitalStorage,
        doctor_id: u32,
        availability: bool,
    ) -> Result<(), HospitalError> {

        let doctor = storage.doctors
            .iter_mut()
            .find(|d| d.doctor_id == doctor_id)
            .ok_or(HospitalError::DoctorNotFound)?;

        doctor.availability = availability;

        Ok(())
    }


    // 8. Calculate consultation fee
    pub fn get_consultation_fee(
        storage: &HospitalStorage,
        doctor_id: u32,
    ) -> Result<f64, HospitalError> {

        let doctor = Self::search_doctor_by_id(
            storage,
            doctor_id,
        )
        .ok_or(HospitalError::DoctorNotFound)?;

        Ok(doctor.calculate_fee())
    }
}
