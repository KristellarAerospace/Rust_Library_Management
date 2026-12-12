
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum HospitalError {
    PatientNotFound,
    DoctorNotFound,
    AppointmentNotFound,

    DuplicatePatientId,
    DuplicateDoctorId,
    DuplicateAppointmentId,

    PatientInactive,
    DoctorUnavailable,

    SlotAlreadyBooked,

    InvalidAppointment,
    InvalidInput(String),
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

            HospitalError::DuplicatePatientId => {
                write!(f, "A patient with this ID already exists.")
            }

            HospitalError::DuplicateDoctorId => {
                write!(f, "A doctor with this ID already exists.")
            }

            HospitalError::DuplicateAppointmentId => {
                write!(f, "An appointment with this ID already exists.")
            }

            HospitalError::PatientInactive => {
                write!(f, "Cannot book appointment: Patient is inactive.")
            }

            HospitalError::DoctorUnavailable => {
                write!(f, "Cannot book appointment: Doctor is unavailable.")
            }

            HospitalError::SlotAlreadyBooked => {
                write!(f, "Doctor already has an appointment in this time slot.")
            }

            HospitalError::InvalidAppointment => {
                write!(f, "Invalid appointment status transition.")
            }

            HospitalError::InvalidInput(message) => {
                write!(f, "Invalid input: {}", message)
            }
        }
    }
}

impl std::error::Error for HospitalError {}
