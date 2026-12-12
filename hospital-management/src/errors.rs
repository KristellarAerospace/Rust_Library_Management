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
    DuplicatePatientId,
    DuplicateDoctorId,
    DuplicateAppointmentId,
    InvalidInput(String),
}

impl fmt::Display for HospitalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PatientNotFound => write!(f, "Patient not found."),
            Self::DoctorNotFound => write!(f, "Doctor not found."),
            Self::AppointmentNotFound => write!(f, "Appointment not found."),
            Self::PatientInactive => write!(f, "Patient is inactive; appointment cannot be booked."),
            Self::DoctorUnavailable => write!(f, "Doctor is unavailable."),
            Self::SlotAlreadyBooked => write!(f, "This doctor's date and time slot is already booked."),
            Self::InvalidAppointment => write!(f, "This appointment status does not allow that operation."),
            Self::DuplicatePatientId => write!(f, "Patient ID already exists."),
            Self::DuplicateDoctorId => write!(f, "Doctor ID already exists."),
            Self::DuplicateAppointmentId => write!(f, "Appointment ID already exists."),
            Self::InvalidInput(msg) => write!(f, "Invalid input: {msg}"),
        }
    }
}
impl std::error::Error for HospitalError {}
