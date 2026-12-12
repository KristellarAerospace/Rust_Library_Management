
use crate::models::patient::Patient;
use crate::models::doctor::Doctor;
use crate::models::appointment::{Appointment, AppointmentStatus};

pub fn find_by_id<T, F>(
    items: &[T],
    id: u32,
    get_id: F,
) -> Option<&T>
where
    F: Fn(&T) -> u32,
{
    items.iter().find(|item| get_id(item) == id)
}

pub fn get_patient_names(patients: &[Patient]) -> Vec<String> {
    patients
        .iter()
        .map(|patient| patient.name.clone())
        .collect()
}

pub fn get_active_patients(patients: &[Patient]) -> Vec<&Patient> {
    patients
        .iter()
        .filter(|patient| {
            patient.status == crate::models::patient::PatientStatus::Active
        })
        .collect()
}

pub fn find_doctor(doctors: &[Doctor], doctor_id: u32) -> Option<&Doctor> {
    doctors
        .iter()
        .find(|doctor| doctor.doctor_id == doctor_id)
}

pub fn get_completed_appointments(
    appointments: &[Appointment],
) -> Vec<&Appointment> {
    appointments
        .iter()
        .filter(|appointment| {
            appointment.status == AppointmentStatus::Completed
        })
        .collect()
}

pub fn calculate_total_revenue(
    appointments: &[Appointment],
    doctors: &[Doctor],
) -> f64 {
    appointments
        .iter()
        .filter(|appointment| {
            appointment.status == AppointmentStatus::Completed
        })
        .fold(0.0, |total, appointment| {
            let fee = doctors
                .iter()
                .find(|doctor| doctor.doctor_id == appointment.doctor_id)
                .map(|doctor| doctor.consultation_fee)
                .unwrap_or(0.0);

            total + fee
        })
}
