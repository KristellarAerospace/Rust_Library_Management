use std::error::Error;
use std::fmt;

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
                write!(f, "Cannot book appointment: patient is inactive.")
            }
            HospitalError::DoctorUnavailable => {
                write!(f, "Cannot book appointment: doctor is unavailable.")
            }
            HospitalError::SlotAlreadyBooked => {
                write!(
                    f,
                    "Doctor already has an appointment at this date and time."
                )
            }
            HospitalError::InvalidAppointment => {
                write!(f, "Invalid appointment state transition or operation.")
            }
            HospitalError::DuplicateId(msg) => write!(f, "Duplicate ID: {msg}"),
            HospitalError::ValidationError(msg) => write!(f, "Validation error: {msg}"),
        }
    }
}

impl Error for HospitalError {}
