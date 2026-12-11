use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use crate::errors::{HospitalError, HospitalResult};
use crate::models::{Appointment, AppointmentStatus, Doctor, Gender, Patient, PatientStatus};
use crate::traits::Validatable;

/// Default filename for the plain-text database.
pub const DEFAULT_DB_PATH: &str = "hospital_db.txt";

const DB_HEADER: &str = "\
# Hospital Appointment & Patient Management System - Text Database
# Format:
# PATIENT|patient_id|name|age|phone|gender|status
# DOCTOR|doctor_id|name|specialization|consultation_fee|availability
# APPOINTMENT|appointment_id|patient_id|doctor_id|appointment_date|appointment_time|status
";

/// Reusable generic search function to locate any record by its `u32` ID.
pub fn find_by_id<T, F>(items: &[T], id: u32, get_id: F) -> Option<&T>
where
    F: Fn(&T) -> u32,
{
    items.iter().find(|item| get_id(item) == id)
}

/// Reusable generic mutable search function to locate and modify a record by its `u32` ID.
pub fn find_by_id_mut<T, F>(items: &mut [T], id: u32, get_id: F) -> Option<&mut T>
where
    F: Fn(&T) -> u32,
{
    items.iter_mut().find(|item| get_id(item) == id)
}

/// Centralized storage shared across all hospital management services.
///
/// Supports both pure in-memory usage (`HospitalStorage::new`) and persistent
/// plain-text file storage (`HospitalStorage::open` / `load_from_file` / `save_to_file`).
#[derive(Debug, Default)]
pub struct HospitalStorage {
    patients: Vec<Patient>,
    doctors: Vec<Doctor>,
    appointments: Vec<Appointment>,
    db_path: Option<PathBuf>,
}

impl HospitalStorage {
    /// Creates an empty in-memory storage instance (no file persistence).
    pub fn new() -> Self {
        Self::default()
    }

    /// Opens a plain-text database file. If the file exists, its records are loaded;
    /// otherwise, a new initialized database file is created at `path`.
    pub fn open(path: impl AsRef<Path>) -> HospitalResult<Self> {
        let path_ref = path.as_ref();
        if path_ref.exists() {
            Self::load_from_file(path_ref)
        } else {
            let storage = Self {
                db_path: Some(path_ref.to_path_buf()),
                ..Self::default()
            };
            storage.save_to_file(path_ref)?;
            Ok(storage)
        }
    }

    /// Loads patients, doctors, and appointments from an existing plain-text database file.
    pub fn load_from_file(path: impl AsRef<Path>) -> HospitalResult<Self> {
        let path_ref = path.as_ref();
        let content = fs::read_to_string(path_ref).map_err(|err| {
            HospitalError::StorageError(format!(
                "Failed to read database file '{}': {}",
                path_ref.display(),
                err
            ))
        })?;

        let mut storage = Self {
            db_path: Some(path_ref.to_path_buf()),
            ..Self::default()
        };

        for (index, raw_line) in content.lines().enumerate() {
            let line_num = index + 1;
            let trimmed = raw_line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }

            let fields = split_escaped_fields(trimmed).map_err(|msg| {
                HospitalError::StorageError(format!("Line {}: {}", line_num, msg))
            })?;

            match fields.first().map(String::as_str) {
                Some("PATIENT") => {
                    let patient = parse_patient(&fields, line_num)?;
                    if find_by_id(&storage.patients, patient.patient_id, |p| p.patient_id).is_some()
                    {
                        return Err(HospitalError::DuplicatePatientId(patient.patient_id));
                    }
                    storage.patients.push(patient);
                }
                Some("DOCTOR") => {
                    let doctor = parse_doctor(&fields, line_num)?;
                    if find_by_id(&storage.doctors, doctor.doctor_id, |d| d.doctor_id).is_some() {
                        return Err(HospitalError::DuplicateDoctorId(doctor.doctor_id));
                    }
                    storage.doctors.push(doctor);
                }
                Some("APPOINTMENT") => {
                    let appointment = parse_appointment(&fields, line_num)?;
                    if find_by_id(&storage.appointments, appointment.appointment_id, |a| {
                        a.appointment_id
                    })
                    .is_some()
                    {
                        return Err(HospitalError::DuplicateAppointmentId(
                            appointment.appointment_id,
                        ));
                    }
                    storage.appointments.push(appointment);
                }
                Some(unknown) => {
                    return Err(HospitalError::StorageError(format!(
                        "Line {}: unknown record type '{}'.",
                        line_num, unknown
                    )));
                }
                None => {}
            }
        }

        Ok(storage)
    }

    /// Returns the attached database file path, if file persistence is enabled.
    pub fn db_path(&self) -> Option<&Path> {
        self.db_path.as_deref()
    }

    /// Persists the current state to the attached database file, if configured.
    /// Does nothing for pure in-memory storage instances.
    pub fn persist(&self) -> HospitalResult<()> {
        if let Some(ref path) = self.db_path {
            self.save_to_file(path)?;
        }
        Ok(())
    }

    /// Serializes all patients, doctors, and appointments into a plain-text file atomically.
    pub fn save_to_file(&self, path: impl AsRef<Path>) -> HospitalResult<()> {
        let path_ref = path.as_ref();
        if let Some(parent) = path_ref.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|err| {
                    HospitalError::StorageError(format!(
                        "Failed to create directory '{}': {}",
                        parent.display(),
                        err
                    ))
                })?;
            }
        }

        let serialized = self.serialize();
        let temp_path = temp_file_path(path_ref);

        fs::write(&temp_path, serialized).map_err(|err| {
            HospitalError::StorageError(format!(
                "Failed to write temporary database file '{}': {}",
                temp_path.display(),
                err
            ))
        })?;

        fs::rename(&temp_path, path_ref).map_err(|err| {
            let _ = fs::remove_file(&temp_path);
            HospitalError::StorageError(format!(
                "Failed to commit database file '{}': {}",
                path_ref.display(),
                err
            ))
        })?;

        Ok(())
    }

    fn serialize(&self) -> String {
        let mut out = String::from(DB_HEADER);

        for p in &self.patients {
            out.push_str(&format!(
                "PATIENT|{}|{}|{}|{}|{}|{}\n",
                p.patient_id,
                escape_field(&p.name),
                p.age,
                escape_field(&p.phone),
                p.gender,
                p.status
            ));
        }

        for d in &self.doctors {
            out.push_str(&format!(
                "DOCTOR|{}|{}|{}|{}|{}\n",
                d.doctor_id,
                escape_field(&d.name),
                escape_field(&d.specialization),
                d.consultation_fee,
                d.availability
            ));
        }

        for a in &self.appointments {
            out.push_str(&format!(
                "APPOINTMENT|{}|{}|{}|{}|{}|{}\n",
                a.appointment_id,
                a.patient_id,
                a.doctor_id,
                escape_field(&a.appointment_date),
                escape_field(&a.appointment_time),
                a.status
            ));
        }

        out
    }

    pub fn patients(&self) -> &[Patient] {
        &self.patients
    }

    pub fn patients_mut(&mut self) -> &mut Vec<Patient> {
        &mut self.patients
    }

    pub fn doctors(&self) -> &[Doctor] {
        &self.doctors
    }

    pub fn doctors_mut(&mut self) -> &mut Vec<Doctor> {
        &mut self.doctors
    }

    pub fn appointments(&self) -> &[Appointment] {
        &self.appointments
    }

    pub fn appointments_mut(&mut self) -> &mut Vec<Appointment> {
        &mut self.appointments
    }

    /// Finds a patient by ID using the generic `find_by_id` helper.
    pub fn get_patient(&self, patient_id: u32) -> Option<&Patient> {
        find_by_id(&self.patients, patient_id, |patient| patient.patient_id)
    }

    /// Finds a mutable patient reference by ID using `find_by_id_mut`.
    pub fn get_patient_mut(&mut self, patient_id: u32) -> Option<&mut Patient> {
        find_by_id_mut(&mut self.patients, patient_id, |patient| patient.patient_id)
    }

    /// Finds a doctor by ID using the generic `find_by_id` helper.
    pub fn get_doctor(&self, doctor_id: u32) -> Option<&Doctor> {
        find_by_id(&self.doctors, doctor_id, |doctor| doctor.doctor_id)
    }

    /// Finds a mutable doctor reference by ID using `find_by_id_mut`.
    pub fn get_doctor_mut(&mut self, doctor_id: u32) -> Option<&mut Doctor> {
        find_by_id_mut(&mut self.doctors, doctor_id, |doctor| doctor.doctor_id)
    }

    /// Finds an appointment by ID using the generic `find_by_id` helper.
    pub fn get_appointment(&self, appointment_id: u32) -> Option<&Appointment> {
        find_by_id(&self.appointments, appointment_id, |appointment| {
            appointment.appointment_id
        })
    }

    /// Finds a mutable appointment reference by ID using `find_by_id_mut`.
    pub fn get_appointment_mut(&mut self, appointment_id: u32) -> Option<&mut Appointment> {
        find_by_id_mut(&mut self.appointments, appointment_id, |appointment| {
            appointment.appointment_id
        })
    }
}

fn temp_file_path(path: &Path) -> PathBuf {
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("hospital_db.txt");
    path.with_file_name(format!(".{}.tmp", file_name))
}

fn escape_field(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '\\' => escaped.push_str("\\\\"),
            '|' => escaped.push_str("\\|"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            other => escaped.push(other),
        }
    }
    escaped
}

fn split_escaped_fields(line: &str) -> Result<Vec<String>, String> {
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut chars = line.chars();

    while let Some(ch) = chars.next() {
        match ch {
            '\\' => {
                let next = chars
                    .next()
                    .ok_or_else(|| "dangling escape character at end of line.".to_string())?;
                match next {
                    '\\' => current.push('\\'),
                    '|' => current.push('|'),
                    'n' => current.push('\n'),
                    'r' => current.push('\r'),
                    other => {
                        return Err(format!("unsupported escape sequence '\\{}'.", other));
                    }
                }
            }
            '|' => {
                fields.push(current);
                current = String::new();
            }
            other => current.push(other),
        }
    }

    fields.push(current);
    Ok(fields)
}

fn parse_patient(fields: &[String], line_num: usize) -> HospitalResult<Patient> {
    if fields.len() != 7 {
        return Err(HospitalError::StorageError(format!(
            "Line {}: expected 7 fields for PATIENT record, found {}.",
            line_num,
            fields.len()
        )));
    }

    let patient_id = fields[1].parse::<u32>().map_err(|_| {
        HospitalError::StorageError(format!(
            "Line {}: invalid patient_id '{}'.",
            line_num, fields[1]
        ))
    })?;
    let age = fields[3].parse::<u8>().map_err(|_| {
        HospitalError::StorageError(format!("Line {}: invalid age '{}'.", line_num, fields[3]))
    })?;
    let gender = Gender::from_str(&fields[5]).map_err(|_| {
        HospitalError::StorageError(format!(
            "Line {}: invalid gender '{}'.",
            line_num, fields[5]
        ))
    })?;
    let status = match fields[6].as_str() {
        "Active" => PatientStatus::Active,
        "Inactive" => PatientStatus::Inactive,
        other => {
            return Err(HospitalError::StorageError(format!(
                "Line {}: invalid patient status '{}'.",
                line_num, other
            )));
        }
    };

    let patient = Patient {
        patient_id,
        name: fields[2].clone(),
        age,
        phone: fields[4].clone(),
        gender,
        status,
    };
    patient.validate()?;
    Ok(patient)
}

fn parse_doctor(fields: &[String], line_num: usize) -> HospitalResult<Doctor> {
    if fields.len() != 6 {
        return Err(HospitalError::StorageError(format!(
            "Line {}: expected 6 fields for DOCTOR record, found {}.",
            line_num,
            fields.len()
        )));
    }

    let doctor_id = fields[1].parse::<u32>().map_err(|_| {
        HospitalError::StorageError(format!(
            "Line {}: invalid doctor_id '{}'.",
            line_num, fields[1]
        ))
    })?;
    let consultation_fee = fields[4].parse::<f64>().map_err(|_| {
        HospitalError::StorageError(format!(
            "Line {}: invalid consultation_fee '{}'.",
            line_num, fields[4]
        ))
    })?;
    let availability = fields[5].parse::<bool>().map_err(|_| {
        HospitalError::StorageError(format!(
            "Line {}: invalid availability '{}'.",
            line_num, fields[5]
        ))
    })?;

    let doctor = Doctor {
        doctor_id,
        name: fields[2].clone(),
        specialization: fields[3].clone(),
        consultation_fee,
        availability,
    };
    doctor.validate()?;
    Ok(doctor)
}

fn parse_appointment(fields: &[String], line_num: usize) -> HospitalResult<Appointment> {
    if fields.len() != 7 {
        return Err(HospitalError::StorageError(format!(
            "Line {}: expected 7 fields for APPOINTMENT record, found {}.",
            line_num,
            fields.len()
        )));
    }

    let appointment_id = fields[1].parse::<u32>().map_err(|_| {
        HospitalError::StorageError(format!(
            "Line {}: invalid appointment_id '{}'.",
            line_num, fields[1]
        ))
    })?;
    let patient_id = fields[2].parse::<u32>().map_err(|_| {
        HospitalError::StorageError(format!(
            "Line {}: invalid patient_id '{}'.",
            line_num, fields[2]
        ))
    })?;
    let doctor_id = fields[3].parse::<u32>().map_err(|_| {
        HospitalError::StorageError(format!(
            "Line {}: invalid doctor_id '{}'.",
            line_num, fields[3]
        ))
    })?;
    let status = match fields[6].as_str() {
        "Scheduled" => AppointmentStatus::Scheduled,
        "Completed" => AppointmentStatus::Completed,
        "Cancelled" => AppointmentStatus::Cancelled,
        other => {
            return Err(HospitalError::StorageError(format!(
                "Line {}: invalid appointment status '{}'.",
                line_num, other
            )));
        }
    };

    let appointment = Appointment {
        appointment_id,
        patient_id,
        doctor_id,
        appointment_date: fields[4].clone(),
        appointment_time: fields[5].clone(),
        status,
    };
    appointment.validate()?;
    Ok(appointment)
}
