use std::collections::BTreeMap;

use crate::errors::{HospitalError, HospitalResult};
use crate::models::{
    is_valid_date, Appointment, AppointmentStatus, Doctor, Patient, PatientStatus,
};
use crate::storage::{find_by_id, HospitalStorage};
use crate::traits::{Calculable, DisplayInfo};

/// Aggregated appointment counts and revenue for a single doctor.
#[derive(Debug, Clone, PartialEq)]
pub struct DoctorAppointmentStats {
    pub doctor_id: u32,
    pub doctor_name: String,
    pub specialization: String,
    pub total_appointments: usize,
    pub scheduled_count: usize,
    pub completed_count: usize,
    pub cancelled_count: usize,
    pub completed_revenue: f64,
}

impl DisplayInfo for DoctorAppointmentStats {
    fn display_info(&self) -> String {
        format!(
            "Doctor [ID: {}] {} ({}) | Total: {} | Scheduled: {} | Completed: {} | Cancelled: {} | Revenue: ${:.2}",
            self.doctor_id,
            self.doctor_name,
            self.specialization,
            self.total_appointments,
            self.scheduled_count,
            self.completed_count,
            self.cancelled_count,
            self.completed_revenue
        )
    }
}

/// Reporting and analytics service powered by Rust iterators (`filter`, `map`, `find`, `collect`, `fold`).
pub struct ReportService;

impl ReportService {
    /// Returns all completed appointments.
    pub fn completed_appointments(storage: &HospitalStorage) -> Vec<&Appointment> {
        storage
            .appointments()
            .iter()
            .filter(|a| a.status == AppointmentStatus::Completed)
            .collect()
    }

    /// Returns all cancelled appointments.
    pub fn cancelled_appointments(storage: &HospitalStorage) -> Vec<&Appointment> {
        storage
            .appointments()
            .iter()
            .filter(|a| a.status == AppointmentStatus::Cancelled)
            .collect()
    }

    /// Returns the total number of completed appointments.
    pub fn completed_appointments_count(storage: &HospitalStorage) -> usize {
        storage
            .appointments()
            .iter()
            .filter(|a| a.status == AppointmentStatus::Completed)
            .count()
    }

    /// Produces human-readable lines for all cancelled appointments using `filter`, `map`, `find`, and `collect`.
    pub fn cancelled_appointment_summaries(storage: &HospitalStorage) -> Vec<String> {
        storage
            .appointments()
            .iter()
            .filter(|a| a.status == AppointmentStatus::Cancelled)
            .map(|a| {
                let patient_name = find_by_id(storage.patients(), a.patient_id, |p| p.patient_id)
                    .map(|p| p.name.as_str())
                    .unwrap_or("Unknown Patient");
                let doctor_name = find_by_id(storage.doctors(), a.doctor_id, |d| d.doctor_id)
                    .map(|d| d.name.as_str())
                    .unwrap_or("Unknown Doctor");

                format!(
                    "{} | Patient: {} | Doctor: {}",
                    a.display_info(),
                    patient_name,
                    doctor_name
                )
            })
            .collect()
    }

    /// Calculates total consultation revenue from all completed appointments using `fold()`.
    pub fn total_completed_revenue(storage: &HospitalStorage) -> f64 {
        storage
            .appointments()
            .iter()
            .filter(|a| a.status == AppointmentStatus::Completed)
            .map(|a| {
                find_by_id(storage.doctors(), a.doctor_id, |d| d.doctor_id)
                    .map(|doctor| doctor.calculate_fee())
                    .unwrap_or(0.0)
            })
            .fold(0.0, |acc, fee| acc + fee)
    }

    /// Returns all appointments scheduled on a specific date (`YYYY-MM-DD`), sorted by time.
    pub fn daily_appointment_report<'a>(
        storage: &'a HospitalStorage,
        date: &str,
    ) -> HospitalResult<Vec<&'a Appointment>> {
        let trimmed = date.trim();
        if !is_valid_date(trimmed) {
            return Err(HospitalError::InvalidInput(
                "Report date must be a valid calendar date in YYYY-MM-DD format.".to_string(),
            ));
        }

        let mut daily: Vec<&Appointment> = storage
            .appointments()
            .iter()
            .filter(|a| a.appointment_date == trimmed)
            .collect();
        daily.sort_by(|a, b| {
            a.appointment_time
                .cmp(&b.appointment_time)
                .then_with(|| a.appointment_id.cmp(&b.appointment_id))
        });
        Ok(daily)
    }

    /// Generates doctor-wise appointment counts and revenue statistics.
    pub fn doctor_wise_statistics(storage: &HospitalStorage) -> Vec<DoctorAppointmentStats> {
        storage
            .doctors()
            .iter()
            .map(|doctor| {
                let doctor_appointments: Vec<&Appointment> = storage
                    .appointments()
                    .iter()
                    .filter(|a| a.doctor_id == doctor.doctor_id)
                    .collect();

                let scheduled_count = doctor_appointments
                    .iter()
                    .filter(|a| a.status == AppointmentStatus::Scheduled)
                    .count();
                let completed_count = doctor_appointments
                    .iter()
                    .filter(|a| a.status == AppointmentStatus::Completed)
                    .count();
                let cancelled_count = doctor_appointments
                    .iter()
                    .filter(|a| a.status == AppointmentStatus::Cancelled)
                    .count();
                let completed_revenue = doctor_appointments
                    .iter()
                    .filter(|a| a.status == AppointmentStatus::Completed)
                    .map(|_| doctor.calculate_fee())
                    .fold(0.0, |acc, fee| acc + fee);

                DoctorAppointmentStats {
                    doctor_id: doctor.doctor_id,
                    doctor_name: doctor.name.clone(),
                    specialization: doctor.specialization.clone(),
                    total_appointments: doctor_appointments.len(),
                    scheduled_count,
                    completed_count,
                    cancelled_count,
                    completed_revenue,
                }
            })
            .collect()
    }

    /// Groups all doctors alphabetically by specialization.
    pub fn doctors_grouped_by_specialization(
        storage: &HospitalStorage,
    ) -> BTreeMap<String, Vec<&Doctor>> {
        let mut grouped: BTreeMap<String, Vec<&Doctor>> = BTreeMap::new();
        for doctor in storage.doctors() {
            grouped
                .entry(doctor.specialization.clone())
                .or_default()
                .push(doctor);
        }
        grouped
    }

    /// Returns all doctors whose specialization matches the query (case-insensitive).
    pub fn doctors_by_specialization<'a>(
        storage: &'a HospitalStorage,
        specialization: &str,
    ) -> HospitalResult<Vec<&'a Doctor>> {
        let normalized = specialization.trim().to_ascii_lowercase();
        if normalized.is_empty() {
            return Err(HospitalError::InvalidInput(
                "Specialization cannot be empty.".to_string(),
            ));
        }

        let doctors = storage
            .doctors()
            .iter()
            .filter(|d| d.specialization.to_ascii_lowercase().contains(&normalized))
            .collect();
        Ok(doctors)
    }

    /// Returns all currently active patients.
    pub fn active_patients(storage: &HospitalStorage) -> Vec<&Patient> {
        storage
            .patients()
            .iter()
            .filter(|p| p.status == PatientStatus::Active)
            .collect()
    }

    /// Transforms any slice of `DisplayInfo` references into formatted strings via `map()` and `collect()`.
    pub fn format_records<T: DisplayInfo>(records: &[&T]) -> Vec<String> {
        records.iter().map(|record| record.display_info()).collect()
    }
}
