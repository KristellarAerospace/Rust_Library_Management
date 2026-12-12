use crate::{errors::HospitalError, models::{Patient, PatientStatus}};
use crate::traits::Validatable;

pub fn register(patients: &mut Vec<Patient>, patient: Patient) -> Result<(), HospitalError> {
    patient.validate().map_err(HospitalError::InvalidInput)?;
    if patients.iter().any(|p| p.patient_id == patient.patient_id) { return Err(HospitalError::DuplicatePatientId); }
    patients.push(patient);
    Ok(())
}
pub fn deactivate(patients: &mut [Patient], id: u32) -> Result<(), HospitalError> {
    let p = patients.iter_mut().find(|p| p.patient_id == id).ok_or(HospitalError::PatientNotFound)?;
    p.status = PatientStatus::Inactive;
    Ok(())
}
