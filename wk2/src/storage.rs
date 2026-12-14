//! Saving and loading records as JSON.

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::errors::HospitalError;
use crate::models::{Appointment, Doctor, Patient};
use crate::services::{AppointmentService, DoctorService, PatientService};

#[derive(Serialize)]
struct SavedRef<'a> {
    patients: &'a [Patient],
    doctors: &'a [Doctor],
    appointments: &'a [Appointment],
}

#[derive(Deserialize)]
struct Saved {
    patients: Vec<Patient>,
    doctors: Vec<Doctor>,
    appointments: Vec<Appointment>,
}

fn storage_error(error: impl std::fmt::Display) -> HospitalError {
    HospitalError::Storage(error.to_string())
}

pub fn save(
    path: &Path,
    patients: &PatientService,
    doctors: &DoctorService,
    appointments: &AppointmentService,
) -> Result<(), HospitalError> {
    let data = SavedRef {
        patients: patients.all(),
        doctors: doctors.all(),
        appointments: appointments.all(),
    };
    let json = serde_json::to_string_pretty(&data).map_err(storage_error)?;
    // Write beside the target, then rename, so a failed write cannot leave a
    // half-written data file.
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".tmp");
    fs::write(&temporary, json).map_err(storage_error)?;
    fs::rename(&temporary, path).map_err(storage_error)
}

/// Reads the records and re-checks them, so that an edited file cannot bypass
/// the business rules.
pub fn load(
    path: &Path,
) -> Result<(PatientService, DoctorService, AppointmentService), HospitalError> {
    let json = fs::read_to_string(path).map_err(storage_error)?;
    let data: Saved = serde_json::from_str(&json).map_err(storage_error)?;

    let mut patients = PatientService::new();
    for patient in data.patients {
        patients.register(patient)?;
    }
    let mut doctors = DoctorService::new();
    for doctor in data.doctors {
        doctors.add(doctor)?;
    }
    let mut appointments = AppointmentService::new();
    for appointment in data.appointments {
        // Status and availability may have changed since booking, so only the
        // references themselves are required here.
        patients
            .find(appointment.patient_id)
            .ok_or(HospitalError::PatientNotFound)?;
        doctors
            .find(appointment.doctor_id)
            .ok_or(HospitalError::DoctorNotFound)?;
        appointments.insert(appointment)?;
    }
    Ok((patients, doctors, appointments))
}
