//! The single error type for the whole crate. Every service returns
//! `Result<_, HospitalError>`, and the menu prints it and keeps running, so
//! none of these is fatal.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HospitalError {
    PatientNotFound,
    DoctorNotFound,
    AppointmentNotFound,
    PatientInactive,
    DoctorUnavailable,
    SlotAlreadyBooked,
    /// A status change the state machine doesn't allow (e.g. completing a cancelled visit).
    InvalidAppointment,
    /// I use one variant for all three record kinds: the caller already knows which kind it was adding.
    DuplicateId(u32),
    /// A record failed `Validatable::validate`, or the menu couldn't parse what was typed.
    Invalid(String),
}

impl fmt::Display for HospitalError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::PatientNotFound => write!(f, "no patient with that ID"),
            Self::DoctorNotFound => write!(f, "no doctor with that ID"),
            Self::AppointmentNotFound => write!(f, "no appointment with that ID"),
            Self::PatientInactive => {
                write!(f, "patient is inactive, only active patients can book")
            }
            Self::DoctorUnavailable => write!(f, "doctor is not available for appointments"),
            Self::SlotAlreadyBooked => {
                write!(f, "doctor already has an appointment at that date and time")
            }
            Self::InvalidAppointment => write!(
                f,
                "only Scheduled appointments can be rescheduled, cancelled or completed"
            ),
            Self::DuplicateId(id) => write!(f, "ID {id} is already in use"),
            Self::Invalid(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for HospitalError {}

/// `Validatable::validate` returns `Result<(), String>` (that's the signature
/// the assignment fixes), so I convert here once. That lets every service write
/// `record.validate()?` instead of mapping the error by hand each time.
impl From<String> for HospitalError {
    fn from(msg: String) -> Self {
        Self::Invalid(msg)
    }
}
