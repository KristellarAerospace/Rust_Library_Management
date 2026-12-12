use hospital_management::models::patient::{Gender, PatientStatus};
use hospital_management::models::appointment::{Appointment, AppointmentStatus};
use hospital_management::services::{PatientService, DoctorService, AppointmentService};
use hospital_management::errors::HospitalError;
use hospital_management::traits::{Validatable, DisplayInfo};
use std::fs;

fn clear_storage() {
    let _ = fs::remove_file("data/patients.json");
    let _ = fs::remove_file("data/doctors.json");
    let _ = fs::remove_file("data/appointments.json");
}

fn setup_services() -> (PatientService, DoctorService, AppointmentService) {
    clear_storage();
    let mut patient_service = PatientService::new();
    let mut doctor_service = DoctorService::new();
    let appointment_service = AppointmentService::new();
    
    patient_service.register_patient(1, "John Doe".to_string(), 30, "1234567890".to_string(), Gender::Male).unwrap();
    patient_service.register_patient(2, "Jane Doe".to_string(), 25, "0987654321".to_string(), Gender::Female).unwrap();
    patient_service.deactivate_patient(2).unwrap();
    
    doctor_service.add_doctor(1, "Dr. Smith".to_string(), "Cardiology".to_string(), 150.0).unwrap();
    doctor_service.add_doctor(2, "Dr. Jones".to_string(), "Neurology".to_string(), 200.0).unwrap();
    doctor_service.set_doctor_availability(2, false).unwrap();
    
    (patient_service, doctor_service, appointment_service)
}

#[test]
fn test_book_appointment_success() {
    let (patient_service, doctor_service, mut appointment_service) = setup_services();
    
    let result = appointment_service.book_appointment(
        1, 1, 1, "2024-01-15".to_string(), "10:00".to_string(),
        &patient_service, &doctor_service
    );
    assert!(result.is_ok());
    let appointment = result.unwrap();
    assert_eq!(appointment.appointment_id, 1);
    assert_eq!(appointment.status, AppointmentStatus::Scheduled);
}

#[test]
fn test_book_appointment_duplicate_id() {
    let (patient_service, doctor_service, mut appointment_service) = setup_services();
    
    appointment_service.book_appointment(
        1, 1, 1, "2024-01-15".to_string(), "10:00".to_string(),
        &patient_service, &doctor_service
    ).unwrap();
    
    let result = appointment_service.book_appointment(
        1, 1, 1, "2024-01-15".to_string(), "11:00".to_string(),
        &patient_service, &doctor_service
    );
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), HospitalError::DuplicateAppointmentId);
}

#[test]
fn test_book_appointment_inactive_patient() {
    let (patient_service, doctor_service, mut appointment_service) = setup_services();
    
    let result = appointment_service.book_appointment(
        1, 2, 1, "2024-01-15".to_string(), "10:00".to_string(),
        &patient_service, &doctor_service
    );
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), HospitalError::PatientInactive);
}

#[test]
fn test_book_appointment_unavailable_doctor() {
    let (patient_service, doctor_service, mut appointment_service) = setup_services();
    
    let result = appointment_service.book_appointment(
        1, 1, 2, "2024-01-15".to_string(), "10:00".to_string(),
        &patient_service, &doctor_service
    );
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), HospitalError::DoctorUnavailable);
}

#[test]
fn test_book_appointment_slot_already_booked() {
    let (patient_service, doctor_service, mut appointment_service) = setup_services();
    
    appointment_service.book_appointment(
        1, 1, 1, "2024-01-15".to_string(), "10:00".to_string(),
        &patient_service, &doctor_service
    ).unwrap();
    
    let result = appointment_service.book_appointment(
        2, 1, 1, "2024-01-15".to_string(), "10:00".to_string(),
        &patient_service, &doctor_service
    );
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), HospitalError::SlotAlreadyBooked);
}

#[test]
fn test_book_appointment_patient_not_found() {
    let (patient_service, doctor_service, mut appointment_service) = setup_services();
    
    let result = appointment_service.book_appointment(
        1, 999, 1, "2024-01-15".to_string(), "10:00".to_string(),
        &patient_service, &doctor_service
    );
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), HospitalError::PatientNotFound);
}

#[test]
fn test_book_appointment_doctor_not_found() {
    let (patient_service, doctor_service, mut appointment_service) = setup_services();
    
    let result = appointment_service.book_appointment(
        1, 1, 999, "2024-01-15".to_string(), "10:00".to_string(),
        &patient_service, &doctor_service
    );
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), HospitalError::DoctorNotFound);
}

#[test]
fn test_reschedule_appointment_valid() {
    let (patient_service, doctor_service, mut appointment_service) = setup_services();
    
    appointment_service.book_appointment(
        1, 1, 1, "2024-01-15".to_string(), "10:00".to_string(),
        &patient_service, &doctor_service
    ).unwrap();
    
    let result = appointment_service.reschedule_appointment(
        1, "2024-01-16".to_string(), "11:00".to_string(), &doctor_service
    );
    assert!(result.is_ok());
    let appointment = result.unwrap();
    assert_eq!(appointment.appointment_date, "2024-01-16");
    assert_eq!(appointment.appointment_time, "11:00");
}

#[test]
fn test_reschedule_appointment_slot_booked() {
    let (patient_service, doctor_service, mut appointment_service) = setup_services();
    
    appointment_service.book_appointment(
        1, 1, 1, "2024-01-15".to_string(), "10:00".to_string(),
        &patient_service, &doctor_service
    ).unwrap();
    appointment_service.book_appointment(
        2, 1, 1, "2024-01-16".to_string(), "11:00".to_string(),
        &patient_service, &doctor_service
    ).unwrap();
    
    let result = appointment_service.reschedule_appointment(
        1, "2024-01-16".to_string(), "11:00".to_string(), &doctor_service
    );
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), HospitalError::SlotAlreadyBooked);
}

#[test]
fn test_cancel_scheduled_appointment() {
    let (patient_service, doctor_service, mut appointment_service) = setup_services();
    
    appointment_service.book_appointment(
        1, 1, 1, "2024-01-15".to_string(), "10:00".to_string(),
        &patient_service, &doctor_service
    ).unwrap();
    
    let result = appointment_service.cancel_appointment(1);
    assert!(result.is_ok());
    assert_eq!(result.unwrap().status, AppointmentStatus::Cancelled);
}

#[test]
fn test_complete_appointment() {
    let (patient_service, doctor_service, mut appointment_service) = setup_services();
    
    appointment_service.book_appointment(
        1, 1, 1, "2024-01-15".to_string(), "10:00".to_string(),
        &patient_service, &doctor_service
    ).unwrap();
    
    let result = appointment_service.complete_appointment(1);
    assert!(result.is_ok());
    assert_eq!(result.unwrap().status, AppointmentStatus::Completed);
}

#[test]
fn test_complete_cancelled_appointment() {
    let (patient_service, doctor_service, mut appointment_service) = setup_services();
    
    appointment_service.book_appointment(
        1, 1, 1, "2024-01-15".to_string(), "10:00".to_string(),
        &patient_service, &doctor_service
    ).unwrap();
    appointment_service.cancel_appointment(1).unwrap();
    
    let result = appointment_service.complete_appointment(1);
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), HospitalError::InvalidAppointment(_)));
}

#[test]
fn test_cancel_completed_appointment() {
    let (patient_service, doctor_service, mut appointment_service) = setup_services();
    
    appointment_service.book_appointment(
        1, 1, 1, "2024-01-15".to_string(), "10:00".to_string(),
        &patient_service, &doctor_service
    ).unwrap();
    appointment_service.complete_appointment(1).unwrap();
    
    let result = appointment_service.cancel_appointment(1);
    assert!(result.is_err());
    assert!(matches!(result.unwrap_err(), HospitalError::InvalidAppointment(_)));
}

#[test]
fn test_cancelled_slot_released_for_new_booking() {
    let (patient_service, doctor_service, mut appointment_service) = setup_services();
    
    appointment_service.book_appointment(
        1, 1, 1, "2024-01-15".to_string(), "10:00".to_string(),
        &patient_service, &doctor_service
    ).unwrap();
    appointment_service.cancel_appointment(1).unwrap();
    
    let result = appointment_service.book_appointment(
        2, 1, 1, "2024-01-15".to_string(), "10:00".to_string(),
        &patient_service, &doctor_service
    );
    assert!(result.is_ok());
    assert_eq!(result.unwrap().appointment_id, 2);
}

#[test]
fn test_search_appointments_by_patient_id() {
    let (patient_service, doctor_service, mut appointment_service) = setup_services();
    
    appointment_service.book_appointment(
        1, 1, 1, "2024-01-15".to_string(), "10:00".to_string(),
        &patient_service, &doctor_service
    ).unwrap();
    appointment_service.book_appointment(
        2, 1, 1, "2024-01-16".to_string(), "11:00".to_string(),
        &patient_service, &doctor_service
    ).unwrap();
    
    let results = appointment_service.search_by_patient_id(1);
    assert_eq!(results.len(), 2);
}

#[test]
fn test_search_appointments_by_doctor_id() {
    let (patient_service, doctor_service, mut appointment_service) = setup_services();
    
    appointment_service.book_appointment(
        1, 1, 1, "2024-01-15".to_string(), "10:00".to_string(),
        &patient_service, &doctor_service
    ).unwrap();
    appointment_service.book_appointment(
        2, 1, 1, "2024-01-16".to_string(), "11:00".to_string(),
        &patient_service, &doctor_service
    ).unwrap();
    
    let results = appointment_service.search_by_doctor_id(1);
    assert_eq!(results.len(), 2);
}

#[test]
fn test_get_completed_appointments() {
    let (patient_service, doctor_service, mut appointment_service) = setup_services();
    
    appointment_service.book_appointment(
        1, 1, 1, "2024-01-15".to_string(), "10:00".to_string(),
        &patient_service, &doctor_service
    ).unwrap();
    appointment_service.book_appointment(
        2, 1, 1, "2024-01-16".to_string(), "11:00".to_string(),
        &patient_service, &doctor_service
    ).unwrap();
    appointment_service.complete_appointment(1).unwrap();
    
    let completed = appointment_service.get_completed_appointments();
    assert_eq!(completed.len(), 1);
    assert_eq!(completed[0].appointment_id, 1);
}

#[test]
fn test_get_cancelled_appointments() {
    let (patient_service, doctor_service, mut appointment_service) = setup_services();
    
    appointment_service.book_appointment(
        1, 1, 1, "2024-01-15".to_string(), "10:00".to_string(),
        &patient_service, &doctor_service
    ).unwrap();
    appointment_service.cancel_appointment(1).unwrap();
    
    let cancelled = appointment_service.get_cancelled_appointments();
    assert_eq!(cancelled.len(), 1);
    assert_eq!(cancelled[0].appointment_id, 1);
}

#[test]
fn test_count_completed_appointments() {
    let (patient_service, doctor_service, mut appointment_service) = setup_services();
    
    appointment_service.book_appointment(
        1, 1, 1, "2024-01-15".to_string(), "10:00".to_string(),
        &patient_service, &doctor_service
    ).unwrap();
    appointment_service.complete_appointment(1).unwrap();
    
    appointment_service.book_appointment(
        2, 1, 1, "2024-01-16".to_string(), "11:00".to_string(),
        &patient_service, &doctor_service
    ).unwrap();
    
    let count = appointment_service.count_completed_appointments();
    assert_eq!(count, 1);
}

#[test]
fn test_calculate_total_revenue() {
    let (patient_service, doctor_service, mut appointment_service) = setup_services();
    
    appointment_service.book_appointment(
        1, 1, 1, "2024-01-15".to_string(), "10:00".to_string(),
        &patient_service, &doctor_service
    ).unwrap();
    appointment_service.complete_appointment(1).unwrap();
    
    appointment_service.book_appointment(
        2, 1, 1, "2024-01-16".to_string(), "11:00".to_string(),
        &patient_service, &doctor_service
    ).unwrap();
    appointment_service.complete_appointment(2).unwrap();
    
    let revenue = appointment_service.calculate_total_revenue(&doctor_service);
    assert_eq!(revenue, 300.0);
}

#[test]
fn test_daily_appointment_report() {
    let (patient_service, doctor_service, mut appointment_service) = setup_services();
    
    appointment_service.book_appointment(
        1, 1, 1, "2024-01-15".to_string(), "10:00".to_string(),
        &patient_service, &doctor_service
    ).unwrap();
    appointment_service.book_appointment(
        2, 1, 1, "2024-01-15".to_string(), "11:00".to_string(),
        &patient_service, &doctor_service
    ).unwrap();
    appointment_service.book_appointment(
        3, 1, 1, "2024-01-16".to_string(), "10:00".to_string(),
        &patient_service, &doctor_service
    ).unwrap();
    
    let daily = appointment_service.daily_appointment_report("2024-01-15");
    assert_eq!(daily.len(), 2);
}

#[test]
fn test_doctor_appointment_statistics() {
    let (patient_service, doctor_service, mut appointment_service) = setup_services();
    
    appointment_service.book_appointment(
        1, 1, 1, "2024-01-15".to_string(), "10:00".to_string(),
        &patient_service, &doctor_service
    ).unwrap();
    appointment_service.complete_appointment(1).unwrap();
    
    appointment_service.book_appointment(
        2, 1, 1, "2024-01-16".to_string(), "11:00".to_string(),
        &patient_service, &doctor_service
    ).unwrap();
    appointment_service.cancel_appointment(2).unwrap();
    
    let stats = appointment_service.doctor_appointment_statistics(&doctor_service);
    let dr_smith = stats.iter().find(|(name, _, _, _)| name == "Dr. Smith").unwrap();
    assert_eq!(*dr_smith, ("Dr. Smith".to_string(), 0, 1, 1));
}

#[test]
fn test_appointment_validation() {
    let appointment = Appointment::new(1, 1, 1, "".to_string(), "10:00".to_string());
    assert!(appointment.validate().is_err());
    
    let appointment = Appointment::new(1, 1, 1, "2024-01-15".to_string(), "".to_string());
    assert!(appointment.validate().is_err());
    
    let appointment = Appointment::new(1, 1, 1, "2024-01-15".to_string(), "10:00".to_string());
    assert!(appointment.validate().is_ok());
}

#[test]
fn test_appointment_display_info() {
    let appointment = Appointment::new(1, 1, 1, "2024-01-15".to_string(), "10:00".to_string());
    appointment.display_info();
}