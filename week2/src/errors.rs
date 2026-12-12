
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum HospitalError {
    PatientNotFound,
    DoctorNotFound,
    AppointmentNotFound,
    PatientInactive,
    DoctorUnavailable,
    SlotAlreadyBooked,
    InvalidAppointment,
}

impl fmt::Display for HospitalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HospitalError::PatientNotFound => write!(f, "Patient not found!"),
            HospitalError::DoctorNotFound => write!(f, "Doctor not found!"),
            HospitalError::AppointmentNotFound => write!(f, "Appointment not found!"),
            HospitalError::PatientInactive => write!(f, "Patient is inactive!"),
            HospitalError::DoctorUnavailable => write!(f, "Doctor is unavailable!"),
            HospitalError::SlotAlreadyBooked => write!(f, "Doctor's time slot is already booked!"),
            HospitalError::InvalidAppointment => write!(f, "Invalid appointment operation!"),
        }
    }
}

impl std::error::Error for HospitalError {}
