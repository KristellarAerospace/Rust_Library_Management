use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HospitalError {
    PatientNotFound,
    DoctorNotFound,
    AppointmentNotFound,
    PatientInactive,
    DoctorUnavailable,
    SlotAlreadyBooked,
    DuplicatePatientId,
    DuplicateDoctorId,
    DuplicateAppointmentId,
    InvalidAppointment,
    InvalidInput(String),
}

impl fmt::Display for HospitalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PatientNotFound => write!(f, "Patient not found"),
            Self::DoctorNotFound => write!(f, "Doctor not found"),
            Self::AppointmentNotFound => write!(f, "Appointment not found"),
            Self::PatientInactive => write!(f, "Patient is inactive"),
            Self::DoctorUnavailable => write!(f, "Doctor is unavailable"),
            Self::SlotAlreadyBooked => write!(f, "Doctor already has an appointment in this time slot"),
            Self::DuplicatePatientId => write!(f, "Patient ID already exists"),
            Self::DuplicateDoctorId => write!(f, "Doctor ID already exists"),
            Self::DuplicateAppointmentId => write!(f, "Appointment ID already exists"),
            Self::InvalidAppointment => write!(f, "Invalid appointment operation or status transition"),
            Self::InvalidInput(message) => write!(f, "Invalid input: {message}"),
        }
    }
}

impl std::error::Error for HospitalError {}
