use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use hospital_management::errors::HospitalError;
use hospital_management::models::{
    Appointment, AppointmentStatus, Doctor, Gender, Patient, PatientStatus,
};
use hospital_management::services::{
    AppointmentService, DoctorService, PatientService, ReportService,
};
use hospital_management::storage::HospitalStorage;

fn unique_temp_db_path(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("system time should be after epoch")
        .as_nanos();
    std::env::temp_dir().join(format!(
        "hospital_mgmt_{}_{}_{}.txt",
        label,
        std::process::id(),
        nanos
    ))
}

#[test]
fn open_creates_db_file_and_persists_all_entities_across_reloads() {
    let db_path = unique_temp_db_path("roundtrip");

    {
        let mut storage = HospitalStorage::open(&db_path).expect("should create new db file");
        assert!(db_path.exists());

        PatientService::register_patient(
            &mut storage,
            Patient::new(101, "Alice Johnson", 32, "+1-555-0101", Gender::Female),
        )
        .unwrap();
        PatientService::register_patient(
            &mut storage,
            Patient::new(102, "Bob Smith", 45, "555-0102", Gender::Male),
        )
        .unwrap();
        PatientService::deactivate_patient(&mut storage, 102).unwrap();

        DoctorService::add_doctor(
            &mut storage,
            Doctor::new(201, "Dr. Priya Nair", "Cardiology", 150.5, true),
        )
        .unwrap();
        DoctorService::add_doctor(
            &mut storage,
            Doctor::new(202, "Dr. Mark Chen", "Neurology", 220.0, false),
        )
        .unwrap();

        AppointmentService::book_appointment(
            &mut storage,
            Appointment::new(301, 101, 201, "2026-12-20", "10:00"),
        )
        .unwrap();
        AppointmentService::book_appointment(
            &mut storage,
            Appointment::new(302, 101, 201, "2026-12-20", "11:00"),
        )
        .unwrap();
        AppointmentService::complete_appointment(&mut storage, 301).unwrap();
        AppointmentService::cancel_appointment(&mut storage, 302).unwrap();
    }

    // Reopen from disk in a fresh HospitalStorage instance and verify full fidelity.
    let reloaded = HospitalStorage::open(&db_path).expect("should reload persisted db file");
    assert_eq!(reloaded.patients().len(), 2);
    assert_eq!(reloaded.doctors().len(), 2);
    assert_eq!(reloaded.appointments().len(), 2);

    assert_eq!(
        PatientService::find_patient_by_id(&reloaded, 102)
            .unwrap()
            .status,
        PatientStatus::Inactive
    );
    assert!(
        !DoctorService::find_doctor_by_id(&reloaded, 202)
            .unwrap()
            .availability
    );
    assert_eq!(
        AppointmentService::find_appointment_by_id(&reloaded, 301)
            .unwrap()
            .status,
        AppointmentStatus::Completed
    );
    assert_eq!(
        AppointmentService::find_appointment_by_id(&reloaded, 302)
            .unwrap()
            .status,
        AppointmentStatus::Cancelled
    );
    assert!((ReportService::total_completed_revenue(&reloaded) - 150.5).abs() < f64::EPSILON);

    let _ = fs::remove_file(&db_path);
}

#[test]
fn special_characters_pipe_and_backslash_round_trip_safely() {
    let db_path = unique_temp_db_path("escaping");

    {
        let mut storage = HospitalStorage::open(&db_path).unwrap();
        PatientService::register_patient(
            &mut storage,
            Patient::new(1, r"A|B \ Senior", 40, "555-0199", Gender::Other),
        )
        .unwrap();
        DoctorService::add_doctor(
            &mut storage,
            Doctor::new(10, "Dr. Ray | Patel", r"ENT \ Head|Neck", 175.0, true),
        )
        .unwrap();
    }

    let reloaded = HospitalStorage::load_from_file(&db_path).unwrap();
    let patient = PatientService::find_patient_by_id(&reloaded, 1).unwrap();
    let doctor = DoctorService::find_doctor_by_id(&reloaded, 10).unwrap();

    assert_eq!(patient.name, r"A|B \ Senior");
    assert_eq!(doctor.name, "Dr. Ray | Patel");
    assert_eq!(doctor.specialization, r"ENT \ Head|Neck");

    let _ = fs::remove_file(&db_path);
}

#[test]
fn corrupted_db_line_returns_storage_error() {
    let db_path = unique_temp_db_path("corrupt");
    fs::write(&db_path, "PATIENT|bad_id|Alice|30|555-0101|Female|Active\n").unwrap();

    let result = HospitalStorage::load_from_file(&db_path);
    assert!(matches!(result, Err(HospitalError::StorageError(_))));

    let _ = fs::remove_file(&db_path);
}
