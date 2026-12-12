use std::error::Error;
use std::fmt;

/// Custom error type representing domain and validation failures in the hospital system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HospitalError {
    PatientNotFound,
    DoctorNotFound,
    AppointmentNotFound,
    PatientInactive,
    DoctorUnavailable,
    SlotAlreadyBooked,
    InvalidAppointment,
    DuplicateId(String),
    ValidationError(String),
}

impl fmt::Display for HospitalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HospitalError::PatientNotFound => write!(f, "Patient not found."),
            HospitalError::DoctorNotFound => write!(f, "Doctor not found."),
            HospitalError::AppointmentNotFound => write!(f, "Appointment not found."),
            HospitalError::PatientInactive => {
                write!(f, "Patient is inactive and cannot book appointments.")
            }
            HospitalError::DoctorUnavailable => {
                write!(f, "Doctor is currently unavailable for appointments.")
            }
            HospitalError::SlotAlreadyBooked => {
                write!(f, "This doctor already has an appointment booked for that date and time slot.")
            }
            HospitalError::InvalidAppointment => {
                write!(f, "Invalid appointment operation or status transition.")
            }
            HospitalError::DuplicateId(msg) => write!(f, "Duplicate ID: {msg}"),
            HospitalError::ValidationError(msg) => write!(f, "Validation error: {msg}"),
        }
    }
}

impl Error for HospitalError {}
