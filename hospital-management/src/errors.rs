use std::fmt;
use std::io;

/// Custom error type representing all domain, validation, and storage failures
/// in the hospital management system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HospitalError {
    PatientNotFound,
    DoctorNotFound,
    AppointmentNotFound,
    PatientInactive,
    DoctorUnavailable,
    SlotAlreadyBooked,
    InvalidAppointment,
    DuplicatePatientId(u32),
    DuplicateDoctorId(u32),
    DuplicateAppointmentId(u32),
    ValidationError(String),
    StorageError(String),
}

impl fmt::Display for HospitalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HospitalError::PatientNotFound => {
                write!(f, "Patient not found.")
            }
            HospitalError::DoctorNotFound => {
                write!(f, "Doctor not found.")
            }
            HospitalError::AppointmentNotFound => {
                write!(f, "Appointment not found.")
            }
            HospitalError::PatientInactive => {
                write!(f, "Patient is inactive and cannot book an appointment.")
            }
            HospitalError::DoctorUnavailable => {
                write!(f, "Doctor is currently unavailable for appointments.")
            }
            HospitalError::SlotAlreadyBooked => {
                write!(
                    f,
                    "The selected date and time slot is already booked for this doctor."
                )
            }
            HospitalError::InvalidAppointment => {
                write!(
                    f,
                    "Invalid appointment operation or status transition."
                )
            }
            HospitalError::DuplicatePatientId(id) => {
                write!(f, "A patient with ID {} already exists.", id)
            }
            HospitalError::DuplicateDoctorId(id) => {
                write!(f, "A doctor with ID {} already exists.", id)
            }
            HospitalError::DuplicateAppointmentId(id) => {
                write!(f, "An appointment with ID {} already exists.", id)
            }
            HospitalError::ValidationError(msg) => {
                write!(f, "Validation error: {}", msg)
            }
            HospitalError::StorageError(msg) => {
                write!(f, "Storage error: {}", msg)
            }
        }
    }
}

impl std::error::Error for HospitalError {}

impl From<io::Error> for HospitalError {
    fn from(err: io::Error) -> Self {
        HospitalError::StorageError(err.to_string())
    }
}
