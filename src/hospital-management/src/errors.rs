#[derive(Debug, PartialEq)]
pub enum HospitalError {
    PatientNotFound,
    DoctorNotFound,
    AppointmentNotFound,
    PatientInactive,
    DoctorUnavailable,
    SlotAlreadyBooked,
    InvalidAppointment,
    DuplicateId,
    InvalidInput(String),
}

impl HospitalError {
    pub fn message(&self) -> &str {
        match self {
            HospitalError::PatientNotFound => "Patient not found",
            HospitalError::DoctorNotFound => "Doctor not found",
            HospitalError::AppointmentNotFound => "Appointment not found",
            HospitalError::PatientInactive => "Patient is inactive",
            HospitalError::DoctorUnavailable => "Doctor is unavailable",
            HospitalError::SlotAlreadyBooked => "Doctor's time slot is already booked",
            HospitalError::InvalidAppointment => "Only scheduled appointments can be changed",
            HospitalError::DuplicateId => "ID already exists",
            HospitalError::InvalidInput(message) => message,
        }
    }
}
