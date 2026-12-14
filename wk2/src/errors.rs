//! The error type shared by every hospital operation.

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
    /// A status change that the appointment's current state does not allow.
    InvalidAppointment(String),
    DuplicatePatientId(u32),
    DuplicateDoctorId(u32),
    DuplicateAppointmentId(u32),
    /// A field failed validation.
    Validation(String),
    /// Records could not be saved or loaded.
    Storage(String),
}

impl fmt::Display for HospitalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PatientNotFound => write!(f, "Patient not found."),
            Self::DoctorNotFound => write!(f, "Doctor not found."),
            Self::AppointmentNotFound => write!(f, "Appointment not found."),
            Self::PatientInactive => write!(f, "Patient is inactive."),
            Self::DoctorUnavailable => write!(f, "Doctor is not available."),
            Self::SlotAlreadyBooked => {
                write!(
                    f,
                    "The doctor already has an appointment in that time slot."
                )
            }
            Self::InvalidAppointment(reason) => write!(f, "Invalid appointment: {reason}."),
            Self::DuplicatePatientId(id) => write!(f, "A patient with ID {id} already exists."),
            Self::DuplicateDoctorId(id) => write!(f, "A doctor with ID {id} already exists."),
            Self::DuplicateAppointmentId(id) => {
                write!(f, "An appointment with ID {id} already exists.")
            }
            Self::Validation(reason) => write!(f, "Invalid input: {reason}."),
            Self::Storage(reason) => write!(f, "Storage error: {reason}."),
        }
    }
}

impl Error for HospitalError {}
