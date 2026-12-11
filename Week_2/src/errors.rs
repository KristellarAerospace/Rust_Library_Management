
use std::fmt;

#[derive(Debug)]
pub enum HospitalError {
    PatientNotFound,
    DoctorNotFound,
    AppointmentNotFound,
    PatientInactive,
    DoctorUnavailable,
    SlotAlreadyBooked,
    InvalidAppointment,
    DuplicatePatientId,
    DuplicateDoctorId,
    DuplicateAppointmentId,
    InvalidInput(String),
}

impl fmt::Display for HospitalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HospitalError::PatientNotFound =>
                write!(f, "Patient not found"),

            HospitalError::DoctorNotFound =>
                write!(f, "Doctor not found"),

            HospitalError::AppointmentNotFound =>
                write!(f, "Appointment not found"),

            HospitalError::PatientInactive =>
                write!(f, "Patient is inactive"),

            HospitalError::DoctorUnavailable =>
                write!(f, "Doctor is unavailable"),

            HospitalError::SlotAlreadyBooked =>
                write!(f, "Doctor's time slot is already booked"),

            HospitalError::InvalidAppointment =>
                write!(f, "Invalid appointment operation"),

            HospitalError::DuplicatePatientId =>
                write!(f, "Patient ID already exists"),

            HospitalError::DuplicateDoctorId =>
                write!(f, "Doctor ID already exists"),

            HospitalError::DuplicateAppointmentId =>
                write!(f, "Appointment ID already exists"),

            HospitalError::InvalidInput(message) =>
                write!(f, "Invalid input: {}", message),
        }
    }
}

impl std::error::Error for HospitalError {}
