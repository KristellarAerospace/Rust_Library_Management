//! Doctor operations: add, look up, filter by specialization, update, toggle availability.

use crate::errors::HospitalError;
use crate::models::Doctor;
use crate::storage::{Storage, find_by_id, find_by_id_mut};
use crate::traits::Validatable;

impl Storage {
    /// Validates `doctor` and takes ownership of it.
    ///
    /// # Errors
    /// `Invalid` if a field is bad, `DuplicateId` if the ID is already taken.
    pub fn add_doctor(&mut self, doctor: Doctor) -> Result<(), HospitalError> {
        doctor.validate()?;
        if self.doctor(doctor.doctor_id).is_some() {
            return Err(HospitalError::DuplicateId(doctor.doctor_id));
        }
        self.doctors.push(doctor);
        Ok(())
    }

    pub fn doctors(&self) -> &[Doctor] {
        &self.doctors
    }

    pub fn doctor(&self, id: u32) -> Option<&Doctor> {
        find_by_id(&self.doctors, id, |d| d.doctor_id)
    }

    /// Exact, case-insensitive match. "cardiology" finds "Cardiology", but
    /// "cardio" finds nothing, because a specialization is a category, not free text.
    pub fn doctors_by_specialization(&self, specialization: &str) -> Vec<&Doctor> {
        let specialization = specialization.trim();
        self.doctors
            .iter()
            .filter(|d| d.specialization.eq_ignore_ascii_case(specialization))
            .collect()
    }

    /// Replaces the stored doctor with the same ID, keeping their current
    /// availability. That has its own operation, `set_doctor_availability`.
    ///
    /// # Errors
    /// `Invalid` if `updated` fails validation, `DoctorNotFound` if the ID is unknown.
    pub fn update_doctor(&mut self, updated: Doctor) -> Result<(), HospitalError> {
        updated.validate()?;
        let stored = find_by_id_mut(&mut self.doctors, updated.doctor_id, |d| d.doctor_id)
            .ok_or(HospitalError::DoctorNotFound)?;
        *stored = Doctor {
            availability: stored.availability,
            ..updated
        };
        Ok(())
    }

    /// Turns new bookings on or off for a doctor. Appointments already
    /// scheduled are left alone. Cancelling them is the front desk's call.
    ///
    /// # Errors
    /// `DoctorNotFound` if the ID is unknown.
    pub fn set_doctor_availability(
        &mut self,
        id: u32,
        available: bool,
    ) -> Result<(), HospitalError> {
        find_by_id_mut(&mut self.doctors, id, |d| d.doctor_id)
            .ok_or(HospitalError::DoctorNotFound)?
            .availability = available;
        Ok(())
    }
}
