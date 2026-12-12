use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum HospitalError {
    PatientNotFound,
    DoctorNotFound,
    AppointmentNotFound,
    PatientInactive,
    DoctorUnavailable,
    SlotAlreadyBooked,
    InvalidAppointment(String),
    DuplicatePatientId,
    DuplicateDoctorId,
    DuplicateAppointmentId,
    InvalidInput(String),
    ValidationError(String),
}

impl fmt::Display for HospitalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HospitalError::PatientNotFound => write!(f, "Patient not found"),
            HospitalError::DoctorNotFound => write!(f, "Doctor not found"),
            HospitalError::AppointmentNotFound => write!(f, "Appointment not found"),
            HospitalError::PatientInactive => write!(f, "Patient is inactive"),
            HospitalError::DoctorUnavailable => write!(f, "Doctor is unavailable"),
            HospitalError::SlotAlreadyBooked => write!(f, "Time slot already booked for this doctor"),
            HospitalError::InvalidAppointment(msg) => write!(f, "Invalid appointment operation: {}", msg),
            HospitalError::DuplicatePatientId => write!(f, "Patient with this ID already exists"),
            HospitalError::DuplicateDoctorId => write!(f, "Doctor with this ID already exists"),
            HospitalError::DuplicateAppointmentId => write!(f, "Appointment with this ID already exists"),
            HospitalError::InvalidInput(msg) => write!(f, "Invalid input: {}", msg),
            HospitalError::ValidationError(msg) => write!(f, "Validation error: {}", msg),
        }
    }
}

impl std::error::Error for HospitalError {}

impl From<String> for HospitalError {
    fn from(s: String) -> Self {
        HospitalError::ValidationError(s)
    }
}

impl From<&str> for HospitalError {
    fn from(s: &str) -> Self {
        HospitalError::ValidationError(s.to_string())
    }
}

pub type HospitalResult<T> = Result<T, HospitalError>;