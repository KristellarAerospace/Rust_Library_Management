use std::error::Error;
use std::fmt;

/// Convenient result alias used throughout the hospital management system.
pub type HospitalResult<T> = Result<T, HospitalError>;

/// Domain-specific errors returned by validation and service operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HospitalError {
    PatientNotFound(u32),
    DoctorNotFound(u32),
    AppointmentNotFound(u32),
    PatientInactive(u32),
    DoctorUnavailable(u32),
    SlotAlreadyBooked {
        doctor_id: u32,
        date: String,
        time: String,
    },
    InvalidAppointment(String),
    DuplicatePatientId(u32),
    DuplicateDoctorId(u32),
    DuplicateAppointmentId(u32),
    InvalidInput(String),
    StorageError(String),
}

impl fmt::Display for HospitalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HospitalError::PatientNotFound(id) => {
                write!(f, "Patient with ID {} was not found.", id)
            }
            HospitalError::DoctorNotFound(id) => {
                write!(f, "Doctor with ID {} was not found.", id)
            }
            HospitalError::AppointmentNotFound(id) => {
                write!(f, "Appointment with ID {} was not found.", id)
            }
            HospitalError::PatientInactive(id) => {
                write!(f, "Patient with ID {} is inactive.", id)
            }
            HospitalError::DoctorUnavailable(id) => {
                write!(f, "Doctor with ID {} is currently unavailable.", id)
            }
            HospitalError::SlotAlreadyBooked {
                doctor_id,
                date,
                time,
            } => write!(
                f,
                "Doctor ID {} already has an appointment booked on {} at {}.",
                doctor_id, date, time
            ),
            HospitalError::InvalidAppointment(reason) => {
                write!(f, "Invalid appointment operation: {}", reason)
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
            HospitalError::InvalidInput(reason) => {
                write!(f, "Invalid input: {}", reason)
            }
            HospitalError::StorageError(reason) => {
                write!(f, "Database storage error: {}", reason)
            }
        }
    }
}

impl Error for HospitalError {}
