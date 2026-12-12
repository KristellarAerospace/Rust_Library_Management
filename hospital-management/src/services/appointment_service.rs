use crate::errors::HospitalError;
use crate::models::{Appointment, AppointmentFeeView, AppointmentStatus, PatientStatus};
use crate::storage::{HospitalStorage, find_by_id, find_by_id_mut};
use crate::traits::{Calculable, DisplayInfo, Validatable};

/// Summary of appointment counts and revenue for a single doctor.
#[derive(Debug, Clone, PartialEq)]
pub struct DoctorAppointmentStats {
    pub doctor_id: u32,
    pub doctor_name: String,
    pub specialization: String,
    pub scheduled_count: usize,
    pub completed_count: usize,
    pub cancelled_count: usize,
    pub completed_revenue: f64,
}

/// Manages appointment booking, transitions, searches, history, and reports.
pub struct AppointmentService;

impl AppointmentService {
    fn is_slot_occupied(
        appointments: &[Appointment],
        doctor_id: u32,
        date: &str,
        time: &str,
        exclude_appointment_id: Option<u32>,
    ) -> bool {
        let target_date = date.trim();
        let target_time = time.trim();

        appointments.iter().any(|appt| {
            if Some(appt.appointment_id) == exclude_appointment_id {
                return false;
            }
            // Cancelled appointments release the doctor's slot for rebooking.
            appt.status != AppointmentStatus::Cancelled
                && appt.doctor_id == doctor_id
                && appt.appointment_date.trim() == target_date
                && appt.appointment_time.trim() == target_time
        })
    }

    pub fn book_appointment(
        storage: &mut HospitalStorage,
        mut appointment: Appointment,
    ) -> Result<(), HospitalError> {
        appointment
            .validate()
            .map_err(HospitalError::ValidationError)?;

        if appointment.status != AppointmentStatus::Scheduled {
            return Err(HospitalError::InvalidAppointment);
        }

        if find_by_id(&storage.appointments, appointment.appointment_id, |a| {
            a.appointment_id
        })
        .is_some()
        {
            return Err(HospitalError::DuplicateId(format!(
                "Appointment ID {} already exists.",
                appointment.appointment_id
            )));
        }

        let patient = find_by_id(&storage.patients, appointment.patient_id, |p| p.patient_id)
            .ok_or(HospitalError::PatientNotFound)?;
        if patient.status != PatientStatus::Active {
            return Err(HospitalError::PatientInactive);
        }

        let doctor = find_by_id(&storage.doctors, appointment.doctor_id, |d| d.doctor_id)
            .ok_or(HospitalError::DoctorNotFound)?;
        if !doctor.availability {
            return Err(HospitalError::DoctorUnavailable);
        }

        appointment.appointment_date = appointment.appointment_date.trim().to_string();
        appointment.appointment_time = appointment.appointment_time.trim().to_string();

        if Self::is_slot_occupied(
            &storage.appointments,
            appointment.doctor_id,
            &appointment.appointment_date,
            &appointment.appointment_time,
            None,
        ) {
            return Err(HospitalError::SlotAlreadyBooked);
        }

        storage.appointments.push(appointment);
        Ok(())
    }

    pub fn get_all_appointments(storage: &HospitalStorage) -> &[Appointment] {
        &storage.appointments
    }

    pub fn view_all_appointments(storage: &HospitalStorage) {
        if storage.appointments.is_empty() {
            println!("No appointments found.");
            return;
        }
        println!("\n--- All Appointments ---");
        for appt in &storage.appointments {
            if let Some(doctor) = find_by_id(&storage.doctors, appt.doctor_id, |d| d.doctor_id) {
                AppointmentFeeView::new(appt, doctor).display_info();
            } else {
                appt.display_info();
            }
        }
    }

    pub fn find_appointment_by_id(
        storage: &HospitalStorage,
        appointment_id: u32,
    ) -> Option<&Appointment> {
        find_by_id(&storage.appointments, appointment_id, |a| a.appointment_id)
    }

    pub fn search_by_patient_id(
        storage: &HospitalStorage,
        patient_id: u32,
    ) -> Vec<&Appointment> {
        storage
            .appointments
            .iter()
            .filter(|a| a.patient_id == patient_id)
            .collect()
    }

    pub fn search_by_doctor_id(
        storage: &HospitalStorage,
        doctor_id: u32,
    ) -> Vec<&Appointment> {
        storage
            .appointments
            .iter()
            .filter(|a| a.doctor_id == doctor_id)
            .collect()
    }

    pub fn reschedule_appointment(
        storage: &mut HospitalStorage,
        appointment_id: u32,
        new_date: String,
        new_time: String,
    ) -> Result<(), HospitalError> {
        let trimmed_date = new_date.trim().to_string();
        let trimmed_time = new_time.trim().to_string();
        if trimmed_date.is_empty() || trimmed_time.is_empty() {
            return Err(HospitalError::ValidationError(
                "New appointment date and time cannot be empty.".to_string(),
            ));
        }

        let current = find_by_id(&storage.appointments, appointment_id, |a| a.appointment_id)
            .ok_or(HospitalError::AppointmentNotFound)?;

        if current.status != AppointmentStatus::Scheduled {
            return Err(HospitalError::InvalidAppointment);
        }

        let doctor_id = current.doctor_id;
        let doctor = find_by_id(&storage.doctors, doctor_id, |d| d.doctor_id)
            .ok_or(HospitalError::DoctorNotFound)?;
        if !doctor.availability {
            return Err(HospitalError::DoctorUnavailable);
        }

        if Self::is_slot_occupied(
            &storage.appointments,
            doctor_id,
            &trimmed_date,
            &trimmed_time,
            Some(appointment_id),
        ) {
            return Err(HospitalError::SlotAlreadyBooked);
        }

        let appt_mut = find_by_id_mut(&mut storage.appointments, appointment_id, |a| {
            a.appointment_id
        })
        .ok_or(HospitalError::AppointmentNotFound)?;

        appt_mut.appointment_date = trimmed_date;
        appt_mut.appointment_time = trimmed_time;
        Ok(())
    }

    pub fn cancel_appointment(
        storage: &mut HospitalStorage,
        appointment_id: u32,
    ) -> Result<(), HospitalError> {
        let appt = find_by_id_mut(&mut storage.appointments, appointment_id, |a| {
            a.appointment_id
        })
        .ok_or(HospitalError::AppointmentNotFound)?;

        if appt.status != AppointmentStatus::Scheduled {
            return Err(HospitalError::InvalidAppointment);
        }

        appt.status = AppointmentStatus::Cancelled;
        Ok(())
    }

    pub fn complete_appointment(
        storage: &mut HospitalStorage,
        appointment_id: u32,
    ) -> Result<(), HospitalError> {
        let appt = find_by_id_mut(&mut storage.appointments, appointment_id, |a| {
            a.appointment_id
        })
        .ok_or(HospitalError::AppointmentNotFound)?;

        if appt.status != AppointmentStatus::Scheduled {
            return Err(HospitalError::InvalidAppointment);
        }

        appt.status = AppointmentStatus::Completed;
        Ok(())
    }

    /// Returns chronological appointment history for a patient.
    pub fn patient_appointment_history(
        storage: &HospitalStorage,
        patient_id: u32,
    ) -> Result<Vec<&Appointment>, HospitalError> {
        if find_by_id(&storage.patients, patient_id, |p| p.patient_id).is_none() {
            return Err(HospitalError::PatientNotFound);
        }
        let mut history = Self::search_by_patient_id(storage, patient_id);
        history.sort_by(|a, b| {
            a.appointment_date
                .cmp(&b.appointment_date)
                .then_with(|| a.appointment_time.cmp(&b.appointment_time))
                .then_with(|| a.appointment_id.cmp(&b.appointment_id))
        });
        Ok(history)
    }

    /// Returns chronological appointment history for a doctor.
    pub fn doctor_appointment_history(
        storage: &HospitalStorage,
        doctor_id: u32,
    ) -> Result<Vec<&Appointment>, HospitalError> {
        if find_by_id(&storage.doctors, doctor_id, |d| d.doctor_id).is_none() {
            return Err(HospitalError::DoctorNotFound);
        }
        let mut history = Self::search_by_doctor_id(storage, doctor_id);
        history.sort_by(|a, b| {
            a.appointment_date
                .cmp(&b.appointment_date)
                .then_with(|| a.appointment_time.cmp(&b.appointment_time))
                .then_with(|| a.appointment_id.cmp(&b.appointment_id))
        });
        Ok(history)
    }

    /// Bonus: Returns all appointments sorted by date, time, and ID.
    pub fn list_appointments_sorted(storage: &HospitalStorage) -> Vec<&Appointment> {
        let mut sorted: Vec<&Appointment> = storage.appointments.iter().collect();
        sorted.sort_by(|a, b| {
            a.appointment_date
                .cmp(&b.appointment_date)
                .then_with(|| a.appointment_time.cmp(&b.appointment_time))
                .then_with(|| a.appointment_id.cmp(&b.appointment_id))
        });
        sorted
    }

    // --- Reporting Methods (Section 8) ---

    pub fn completed_and_cancelled_appointments(storage: &HospitalStorage) -> Vec<&Appointment> {
        storage
            .appointments
            .iter()
            .filter(|a| {
                matches!(
                    a.status,
                    AppointmentStatus::Completed | AppointmentStatus::Cancelled
                )
            })
            .collect()
    }

    pub fn completed_appointment_count(storage: &HospitalStorage) -> usize {
        storage
            .appointments
            .iter()
            .filter(|a| a.status == AppointmentStatus::Completed)
            .count()
    }

    pub fn cancelled_appointments(storage: &HospitalStorage) -> Vec<&Appointment> {
        storage
            .appointments
            .iter()
            .filter(|a| a.status == AppointmentStatus::Cancelled)
            .collect()
    }

    /// Calculates total consultation revenue from completed appointments using `fold()`.
    pub fn total_completed_revenue(storage: &HospitalStorage) -> f64 {
        storage
            .appointments
            .iter()
            .filter(|a| a.status == AppointmentStatus::Completed)
            .map(|appt| {
                find_by_id(&storage.doctors, appt.doctor_id, |d| d.doctor_id)
                    .map(|doc| AppointmentFeeView::new(appt, doc).calculate_fee())
                    .unwrap_or(0.0)
            })
            .fold(0.0, |acc, fee| acc + fee)
    }

    pub fn daily_appointment_report<'a>(
        storage: &'a HospitalStorage,
        date: &str,
    ) -> Vec<&'a Appointment> {
        let target_date = date.trim();
        let mut daily: Vec<&Appointment> = storage
            .appointments
            .iter()
            .filter(|a| a.appointment_date.trim() == target_date)
            .collect();
        daily.sort_by(|a, b| {
            a.appointment_time
                .cmp(&b.appointment_time)
                .then_with(|| a.appointment_id.cmp(&b.appointment_id))
        });
        daily
    }

    /// Bonus: Generates per-doctor appointment counts and completed consultation revenue.
    pub fn doctor_wise_statistics(storage: &HospitalStorage) -> Vec<DoctorAppointmentStats> {
        storage
            .doctors
            .iter()
            .map(|doc| {
                let doc_appts: Vec<&Appointment> = storage
                    .appointments
                    .iter()
                    .filter(|a| a.doctor_id == doc.doctor_id)
                    .collect();

                let scheduled_count = doc_appts
                    .iter()
                    .filter(|a| a.status == AppointmentStatus::Scheduled)
                    .count();
                let completed_count = doc_appts
                    .iter()
                    .filter(|a| a.status == AppointmentStatus::Completed)
                    .count();
                let cancelled_count = doc_appts
                    .iter()
                    .filter(|a| a.status == AppointmentStatus::Cancelled)
                    .count();
                let completed_revenue = doc_appts
                    .iter()
                    .filter(|a| a.status == AppointmentStatus::Completed)
                    .map(|appt| AppointmentFeeView::new(appt, doc).calculate_fee())
                    .fold(0.0, |acc, fee| acc + fee);

                DoctorAppointmentStats {
                    doctor_id: doc.doctor_id,
                    doctor_name: doc.name.clone(),
                    specialization: doc.specialization.clone(),
                    scheduled_count,
                    completed_count,
                    cancelled_count,
                    completed_revenue,
                }
            })
            .collect()
    }

    pub fn display_operational_reports(storage: &HospitalStorage, report_date: Option<&str>) {
        println!("\n========== OPERATIONAL REPORTS ==========");

        let completed_count = Self::completed_appointment_count(storage);
        let total_revenue = Self::total_completed_revenue(storage);
        println!("Completed Appointments Count : {}", completed_count);
        println!("Total Completed Revenue      : ${:.2}", total_revenue);

        let completed_or_cancelled = Self::completed_and_cancelled_appointments(storage);
        println!(
            "\n-- Completed & Cancelled Appointments ({}) --",
            completed_or_cancelled.len()
        );
        if completed_or_cancelled.is_empty() {
            println!("None.");
        } else {
            for appt in completed_or_cancelled {
                appt.display_info();
            }
        }

        let cancelled = Self::cancelled_appointments(storage);
        println!("\n-- Cancelled Appointments ({}) --", cancelled.len());
        if cancelled.is_empty() {
            println!("None.");
        } else {
            for appt in cancelled {
                appt.display_info();
            }
        }

        if let Some(date) = report_date {
            let daily = Self::daily_appointment_report(storage, date);
            println!("\n-- Daily Appointment Report for {} ({}) --", date, daily.len());
            if daily.is_empty() {
                println!("No appointments scheduled for this date.");
            } else {
                for appt in daily {
                    appt.display_info();
                }
            }
        }

        let stats = Self::doctor_wise_statistics(storage);
        println!("\n-- Doctor-Wise Appointment Statistics --");
        if stats.is_empty() {
            println!("No doctors registered.");
        } else {
            for stat in stats {
                println!(
                    "Dr. {} (ID: {}, {}) | Scheduled: {} | Completed: {} | Cancelled: {} | Revenue: ${:.2}",
                    stat.doctor_name,
                    stat.doctor_id,
                    stat.specialization,
                    stat.scheduled_count,
                    stat.completed_count,
                    stat.cancelled_count,
                    stat.completed_revenue
                );
            }
        }
        println!("=========================================\n");
    }
}
