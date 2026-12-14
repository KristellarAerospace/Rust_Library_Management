mod common;

use common::{booking, doctor, hospital};
use hospital_management::errors::HospitalError;
use hospital_management::models::{AppointmentStatus, PatientStatus};
use hospital_management::storage;

#[test]
fn books_for_an_active_patient_and_available_doctor() {
    let (patients, doctors, mut appointments) = hospital();
    appointments
        .book(booking(100, 1, 10, "10:00"), &patients, &doctors)
        .unwrap();
    let booked = appointments.find(100).unwrap();
    assert_eq!(booked.status, AppointmentStatus::Scheduled);
    assert_eq!(booked.fee, 800.0);
}

#[test]
fn rejects_an_inactive_patient() {
    let (mut patients, doctors, mut appointments) = hospital();
    patients.set_status(1, PatientStatus::Inactive).unwrap();
    assert_eq!(
        appointments.book(booking(100, 1, 10, "10:00"), &patients, &doctors),
        Err(HospitalError::PatientInactive)
    );
}

#[test]
fn rejects_an_unavailable_doctor() {
    let (patients, mut doctors, mut appointments) = hospital();
    doctors.set_availability(10, false).unwrap();
    assert_eq!(
        appointments.book(booking(100, 1, 10, "10:00"), &patients, &doctors),
        Err(HospitalError::DoctorUnavailable)
    );
}

#[test]
fn rejects_an_occupied_slot() {
    let (patients, doctors, mut appointments) = hospital();
    appointments
        .book(booking(100, 1, 10, "10:00"), &patients, &doctors)
        .unwrap();
    assert_eq!(
        appointments.book(booking(101, 2, 10, "10:00"), &patients, &doctors),
        Err(HospitalError::SlotAlreadyBooked)
    );
    // Another doctor is free at the same time.
    assert_eq!(
        appointments.book(booking(101, 2, 20, "10:00"), &patients, &doctors),
        Ok(())
    );
}

#[test]
fn rejects_bad_references_ids_dates_and_times() {
    let (patients, doctors, mut appointments) = hospital();
    let mut book = |b| appointments.book(b, &patients, &doctors);
    assert_eq!(
        book(booking(1, 99, 10, "10:00")),
        Err(HospitalError::PatientNotFound)
    );
    assert_eq!(
        book(booking(1, 1, 99, "10:00")),
        Err(HospitalError::DoctorNotFound)
    );
    for time in ["9:00", "24:00", "10:60", "+1:00", "ten"] {
        assert!(matches!(
            book(booking(1, 1, 10, time)),
            Err(HospitalError::Validation(_))
        ));
    }
    for date in ["2026-02-29", "2026-13-01", "2026-04-31", "15-12-2026"] {
        let mut request = booking(1, 1, 10, "10:00");
        request.date = date.to_string();
        assert!(matches!(book(request), Err(HospitalError::Validation(_))));
    }
    book(booking(1, 1, 10, "10:00")).unwrap();
    assert_eq!(
        book(booking(1, 2, 20, "11:00")),
        Err(HospitalError::DuplicateAppointmentId(1))
    );
}

#[test]
fn reschedules_to_a_free_slot_and_releases_the_old_one() {
    let (patients, doctors, mut appointments) = hospital();
    appointments
        .book(booking(100, 1, 10, "10:00"), &patients, &doctors)
        .unwrap();
    appointments
        .reschedule(100, "2026-12-16", "11:30", &patients, &doctors)
        .unwrap();
    let moved = appointments.find(100).unwrap();
    assert_eq!(moved.appointment_date, "2026-12-16");
    assert_eq!(moved.appointment_time, "11:30");
    assert_eq!(
        appointments.book(booking(101, 2, 10, "10:00"), &patients, &doctors),
        Ok(())
    );
}

#[test]
fn failed_reschedule_changes_nothing() {
    let (patients, doctors, mut appointments) = hospital();
    appointments
        .book(booking(100, 1, 10, "10:00"), &patients, &doctors)
        .unwrap();
    appointments
        .book(booking(101, 2, 10, "11:00"), &patients, &doctors)
        .unwrap();
    assert_eq!(
        appointments.reschedule(101, "2026-12-15", "10:00", &patients, &doctors),
        Err(HospitalError::SlotAlreadyBooked)
    );
    assert_eq!(appointments.find(101).unwrap().appointment_time, "11:00");
}

#[test]
fn cancellation_releases_the_slot() {
    let (patients, doctors, mut appointments) = hospital();
    appointments
        .book(booking(100, 1, 10, "10:00"), &patients, &doctors)
        .unwrap();
    appointments.cancel(100).unwrap();
    assert_eq!(
        appointments.find(100).unwrap().status,
        AppointmentStatus::Cancelled
    );
    assert_eq!(
        appointments.book(booking(101, 2, 10, "10:00"), &patients, &doctors),
        Ok(())
    );
}

#[test]
fn cancelled_and_completed_appointments_are_final() {
    let (patients, doctors, mut appointments) = hospital();
    appointments
        .book(booking(100, 1, 10, "10:00"), &patients, &doctors)
        .unwrap();
    appointments
        .book(booking(101, 2, 10, "11:00"), &patients, &doctors)
        .unwrap();
    appointments.cancel(100).unwrap();
    appointments.complete(101).unwrap();

    for result in [
        appointments.complete(100),
        appointments.cancel(100),
        appointments.cancel(101),
        appointments.complete(101),
        appointments.reschedule(101, "2026-12-20", "09:00", &patients, &doctors),
    ] {
        assert!(matches!(result, Err(HospitalError::InvalidAppointment(_))));
    }
    assert_eq!(
        appointments.cancel(999),
        Err(HospitalError::AppointmentNotFound)
    );
}

#[test]
fn reports_count_only_completed_revenue_at_the_booked_fee() {
    let (patients, mut doctors, mut appointments) = hospital();
    for (id, doctor_id, time) in [(1, 10, "12:00"), (2, 20, "09:00"), (3, 10, "10:00")] {
        appointments
            .book(booking(id, 1, doctor_id, time), &patients, &doctors)
            .unwrap();
    }
    appointments.complete(1).unwrap();
    appointments.complete(2).unwrap();
    appointments.cancel(3).unwrap();
    doctors.update(doctor(10, "Cardiology", 9999.0)).unwrap();

    assert_eq!(appointments.completed_count(), 2);
    assert_eq!(appointments.total_revenue(), 1300.0);
    assert_eq!(
        appointments.by_status(AppointmentStatus::Cancelled).len(),
        1
    );
    let daily: Vec<u32> = appointments
        .on_date("2026-12-15")
        .iter()
        .map(|a| a.appointment_id)
        .collect();
    assert_eq!(daily, vec![2, 3, 1]);
    let first = &appointments.doctor_stats(&doctors)[0];
    assert_eq!((first.completed, first.cancelled), (1, 1));
    assert_eq!(first.revenue, 800.0);
}

#[test]
fn saves_and_loads_records_and_rejects_a_tampered_file() {
    let (patients, doctors, mut appointments) = hospital();
    appointments
        .book(booking(100, 1, 10, "10:00"), &patients, &doctors)
        .unwrap();
    let path = std::env::temp_dir().join(format!("hospital-test-{}.json", std::process::id()));
    storage::save(&path, &patients, &doctors, &appointments).unwrap();
    let (loaded_patients, loaded_doctors, loaded) = storage::load(&path).unwrap();
    assert_eq!(loaded_patients.all(), patients.all());
    assert_eq!(loaded_doctors.all(), doctors.all());
    assert_eq!(loaded.all(), appointments.all());

    let json = std::fs::read_to_string(&path).unwrap();
    let tampered = json.replace(
        "\"patient_id\": 1,\n      \"doctor_id\"",
        "\"patient_id\": 77,\n      \"doctor_id\"",
    );
    assert_ne!(json, tampered);
    std::fs::write(&path, tampered).unwrap();
    assert!(matches!(
        storage::load(&path),
        Err(HospitalError::PatientNotFound)
    ));
    std::fs::remove_file(&path).unwrap();
}
