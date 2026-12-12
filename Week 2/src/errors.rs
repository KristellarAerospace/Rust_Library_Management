use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum HospitalError {
    PatientNotFound(u32),
    DoctorNotFound(u32),
    AppointmentNotFound(u32),
    PatientInactive(u32),
    PatientAlreadyInactive(u32),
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
    ValidationError(String),
}

impl fmt::Display for HospitalError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            HospitalError::PatientNotFound(id) => write!(f, "No patient found with ID {}.", id),
            HospitalError::DoctorNotFound(id) => write!(f, "No doctor found with ID {}.", id),
            HospitalError::AppointmentNotFound(id) => {
                write!(f, "No appointment found with ID {}.", id)
            }
            HospitalError::PatientInactive(id) => {
                write!(f, "Patient {} is inactive and cannot book appointments.", id)
            }
            HospitalError::PatientAlreadyInactive(id) => {
                write!(f, "Patient {} is already inactive.", id)
            }
            HospitalError::DoctorUnavailable(id) => {
                write!(f, "Doctor {} is currently not available.", id)
            }
            HospitalError::SlotAlreadyBooked {
                doctor_id,
                date,
                time,
            } => write!(
                f,
                "Doctor {} already has an appointment on {} at {}.",
                doctor_id, date, time
            ),
            HospitalError::InvalidAppointment(reason) => write!(f, "{}", reason),
            HospitalError::DuplicatePatientId(id) => {
                write!(f, "A patient with ID {} already exists.", id)
            }
            HospitalError::DuplicateDoctorId(id) => {
                write!(f, "A doctor with ID {} already exists.", id)
            }
            HospitalError::DuplicateAppointmentId(id) => {
                write!(f, "An appointment with ID {} already exists.", id)
            }
            HospitalError::ValidationError(message) => write!(f, "Validation failed: {}", message),
        }
    }
}

impl Error for HospitalError {}

impl From<String> for HospitalError {
    fn from(message: String) -> HospitalError {
        HospitalError::ValidationError(message)
    }
}
