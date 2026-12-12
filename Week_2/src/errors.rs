
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum HospitalError {
    DuplicatePatientId,
    DuplicateDoctorId,
    DuplicateAppointmentId,

    PatientNotFound,
    DoctorNotFound,
    AppointmentNotFound,

    PatientInactive,
    DoctorUnavailable,
    SlotAlreadyBooked,

    InvalidPatient,
    InvalidDoctor,
    InvalidAppointment,

    AppointmentAlreadyCancelled,
    AppointmentAlreadyCompleted,
    InvalidAppointmentStatus,
}

impl fmt::Display for HospitalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            HospitalError::DuplicatePatientId =>
                "Patient ID already exists",

            HospitalError::DuplicateDoctorId =>
                "Doctor ID already exists",

            HospitalError::DuplicateAppointmentId =>
                "Appointment ID already exists",

            HospitalError::PatientNotFound =>
                "Patient not found",

            HospitalError::DoctorNotFound =>
                "Doctor not found",

            HospitalError::AppointmentNotFound =>
                "Appointment not found",

            HospitalError::PatientInactive =>
                "Patient is inactive",

            HospitalError::DoctorUnavailable =>
                "Doctor is unavailable",

            HospitalError::SlotAlreadyBooked =>
                "Doctor already has an appointment at this time",

            HospitalError::InvalidPatient =>
                "Patient details are invalid",

            HospitalError::InvalidDoctor =>
                "Doctor details are invalid",

            HospitalError::InvalidAppointment =>
                "Appointment details are invalid",

            HospitalError::AppointmentAlreadyCancelled =>
                "Appointment is already cancelled",

            HospitalError::AppointmentAlreadyCompleted =>
                "Appointment is already completed",

            HospitalError::InvalidAppointmentStatus =>
                "Invalid appointment status transition",
        };

        write!(f, "{}", message)
    }
}

impl std::error::Error for HospitalError {}
