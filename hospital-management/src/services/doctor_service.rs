use crate::{errors::HospitalError, models::Doctor};
use crate::traits::Validatable;

pub fn add(doctors: &mut Vec<Doctor>, doctor: Doctor) -> Result<(), HospitalError> {
    doctor.validate().map_err(HospitalError::InvalidInput)?;
    if doctors.iter().any(|d| d.doctor_id == doctor.doctor_id) { return Err(HospitalError::DuplicateDoctorId); }
    doctors.push(doctor);
    Ok(())
}
