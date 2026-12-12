use crate::errors::HospitalError;
use crate::models::{Appointment, AppointmentStatus, BillableAppointment, PatientStatus};
use crate::services::{DoctorService, PatientService};
use crate::traits::{find_by_id, find_by_id_mut, Calculable, DisplayInfo, Validatable};

/// Aggregated appointment and revenue metrics for a single doctor.
#[derive(Debug, Clone, PartialEq)]
pub struct DoctorAppointmentStats {
    pub doctor_id: u32,
    pub doctor_name: String,
    pub specialization: String,
    pub total_appointments: usize,
    pub scheduled_count: usize,
    pub completed_count: usize,
    pub cancelled_count: usize,
    pub total_revenue: f64,
}

/// Manages appointment scheduling, lifecycle transitions, history, and operational reports.
#[derive(Debug, Default, Clone)]
pub struct AppointmentService {
    appointments: Vec<Appointment>,
}

impl AppointmentService {
    /// Creates an empty `AppointmentService`.
    pub fn new() -> Self {
        Self {
            appointments: Vec::new(),
        }
    }

    /// Creates an `AppointmentService` preloaded with existing appointment records.
    pub fn with_appointments(appointments: Vec<Appointment>) -> Self {
        Self { appointments }
    }

    /// Books a new appointment while enforcing all patient, doctor, uniqueness, and slot rules.
    pub fn book_appointment(
        &mut self,
        mut appointment: Appointment,
        patient_service: &PatientService,
        doctor_service: &DoctorService,
    ) -> Result<(), HospitalError> {
        appointment.appointment_date = appointment.appointment_date.trim().to_string();
        appointment.appointment_time = appointment.appointment_time.trim().to_string();

        appointment
            .validate()
            .map_err(HospitalError::ValidationError)?;

        if appointment.status != AppointmentStatus::Scheduled {
            return Err(HospitalError::InvalidAppointment);
        }

        if find_by_id(&self.appointments, appointment.appointment_id, |a| {
            a.appointment_id
        })
        .is_some()
        {
            return Err(HospitalError::DuplicateAppointmentId(
                appointment.appointment_id,
            ));
        }

        let patient = patient_service
            .find_by_id(appointment.patient_id)
            .ok_or(HospitalError::PatientNotFound)?;
        if patient.status != PatientStatus::Active {
            return Err(HospitalError::PatientInactive);
        }

        let doctor = doctor_service
            .find_by_id(appointment.doctor_id)
            .ok_or(HospitalError::DoctorNotFound)?;
        if !doctor.availability {
            return Err(HospitalError::DoctorUnavailable);
        }

        if self.is_slot_occupied(
            appointment.doctor_id,
            &appointment.appointment_date,
            &appointment.appointment_time,
            None,
        ) {
            return Err(HospitalError::SlotAlreadyBooked);
        }

        self.appointments.push(appointment);
        Ok(())
    }

    /// Returns a slice of all appointments.
    pub fn get_all_appointments(&self) -> &[Appointment] {
        &self.appointments
    }

    /// Displays all appointments to stdout.
    pub fn display_all_appointments(&self) {
        if self.appointments.is_empty() {
            println!("No appointments found.");
            return;
        }
        println!("\n--- All Appointments ({}) ---", self.appointments.len());
        for appt in &self.appointments {
            appt.display_info();
        }
    }

    /// Searches for an appointment by unique `appointment_id`.
    pub fn find_by_id(&self, id: u32) -> Option<&Appointment> {
        find_by_id(&self.appointments, id, |a| a.appointment_id)
    }

    /// Returns all appointments belonging to a specific patient.
    pub fn search_by_patient_id(&self, patient_id: u32) -> Vec<&Appointment> {
        self.appointments
            .iter()
            .filter(|a| a.patient_id == patient_id)
            .collect()
    }

    /// Returns all appointments belonging to a specific doctor.
    pub fn search_by_doctor_id(&self, doctor_id: u32) -> Vec<&Appointment> {
        self.appointments
            .iter()
            .filter(|a| a.doctor_id == doctor_id)
            .collect()
    }

    /// Reschedules an existing `Scheduled` appointment to a new available date and time slot.
    pub fn reschedule_appointment(
        &mut self,
        appointment_id: u32,
        new_date: String,
        new_time: String,
        doctor_service: &DoctorService,
    ) -> Result<(), HospitalError> {
        let trimmed_date = new_date.trim().to_string();
        let trimmed_time = new_time.trim().to_string();
        Appointment::validate_slot_format(&trimmed_date, &trimmed_time)
            .map_err(HospitalError::ValidationError)?;

        let existing = find_by_id(&self.appointments, appointment_id, |a| a.appointment_id)
            .ok_or(HospitalError::AppointmentNotFound)?;

        if existing.status != AppointmentStatus::Scheduled {
            return Err(HospitalError::InvalidAppointment);
        }

        let doctor_id = existing.doctor_id;
        let doctor = doctor_service
            .find_by_id(doctor_id)
            .ok_or(HospitalError::DoctorNotFound)?;
        if !doctor.availability {
            return Err(HospitalError::DoctorUnavailable);
        }

        if self.is_slot_occupied(doctor_id, &trimmed_date, &trimmed_time, Some(appointment_id)) {
            return Err(HospitalError::SlotAlreadyBooked);
        }

        let appt = find_by_id_mut(&mut self.appointments, appointment_id, |a| a.appointment_id)
            .ok_or(HospitalError::AppointmentNotFound)?;
        appt.appointment_date = trimmed_date;
        appt.appointment_time = trimmed_time;
        Ok(())
    }

    /// Cancels a `Scheduled` appointment, releasing the doctor's time slot.
    /// Completed or already-cancelled appointments return `HospitalError::InvalidAppointment`.
    pub fn cancel_appointment(&mut self, appointment_id: u32) -> Result<(), HospitalError> {
        let appt = find_by_id_mut(&mut self.appointments, appointment_id, |a| a.appointment_id)
            .ok_or(HospitalError::AppointmentNotFound)?;

        match appt.status {
            AppointmentStatus::Scheduled => {
                appt.status = AppointmentStatus::Cancelled;
                Ok(())
            }
            AppointmentStatus::Completed | AppointmentStatus::Cancelled => {
                Err(HospitalError::InvalidAppointment)
            }
        }
    }

    /// Completes a `Scheduled` appointment.
    /// Cancelled or already-completed appointments return `HospitalError::InvalidAppointment`.
    pub fn complete_appointment(&mut self, appointment_id: u32) -> Result<(), HospitalError> {
        let appt = find_by_id_mut(&mut self.appointments, appointment_id, |a| a.appointment_id)
            .ok_or(HospitalError::AppointmentNotFound)?;

        match appt.status {
            AppointmentStatus::Scheduled => {
                appt.status = AppointmentStatus::Completed;
                Ok(())
            }
            AppointmentStatus::Cancelled | AppointmentStatus::Completed => {
                Err(HospitalError::InvalidAppointment)
            }
        }
    }

    /// Returns appointment history for a patient, sorted chronologically by date and time.
    pub fn get_patient_history(&self, patient_id: u32) -> Vec<&Appointment> {
        let mut history = self.search_by_patient_id(patient_id);
        sort_appointments_chronologically(&mut history);
        history
    }

    /// Returns appointment history for a doctor, sorted chronologically by date and time.
    pub fn get_doctor_history(&self, doctor_id: u32) -> Vec<&Appointment> {
        let mut history = self.search_by_doctor_id(doctor_id);
        sort_appointments_chronologically(&mut history);
        history
    }

    /// Displays chronological appointment history for a patient.
    pub fn display_patient_history(&self, patient_id: u32) {
        let history = self.get_patient_history(patient_id);
        println!(
            "\n--- Appointment History for Patient ID {} ({}) ---",
            patient_id,
            history.len()
        );
        if history.is_empty() {
            println!("No appointment history found for this patient.");
        } else {
            for appt in history {
                appt.display_info();
            }
        }
    }

    /// Displays chronological appointment history for a doctor.
    pub fn display_doctor_history(&self, doctor_id: u32) {
        let history = self.get_doctor_history(doctor_id);
        println!(
            "\n--- Appointment History for Doctor ID {} ({}) ---",
            doctor_id,
            history.len()
        );
        if history.is_empty() {
            println!("No appointment history found for this doctor.");
        } else {
            for appt in history {
                appt.display_info();
            }
        }
    }

    /// Returns all appointments sorted chronologically by date and time.
    pub fn get_appointments_sorted_by_datetime(&self) -> Vec<&Appointment> {
        let mut sorted: Vec<&Appointment> = self.appointments.iter().collect();
        sort_appointments_chronologically(&mut sorted);
        sorted
    }

    /// Returns all `Completed` appointments.
    pub fn get_completed_appointments(&self) -> Vec<&Appointment> {
        self.appointments
            .iter()
            .filter(|a| a.status == AppointmentStatus::Completed)
            .collect()
    }

    /// Returns the total count of `Completed` appointments.
    pub fn count_completed_appointments(&self) -> usize {
        self.appointments
            .iter()
            .filter(|a| a.status == AppointmentStatus::Completed)
            .count()
    }

    /// Returns all `Cancelled` appointments.
    pub fn get_cancelled_appointments(&self) -> Vec<&Appointment> {
        self.appointments
            .iter()
            .filter(|a| a.status == AppointmentStatus::Cancelled)
            .collect()
    }

    /// Returns `(completed_appointments, cancelled_appointments)`.
    pub fn completed_and_cancelled_report(&self) -> (Vec<&Appointment>, Vec<&Appointment>) {
        (
            self.get_completed_appointments(),
            self.get_cancelled_appointments(),
        )
    }

    /// Calculates total consultation revenue across all `Completed` appointments using `fold()`.
    pub fn calculate_total_revenue(&self, doctor_service: &DoctorService) -> f64 {
        self.appointments
            .iter()
            .filter(|a| a.status == AppointmentStatus::Completed)
            .map(|appt| {
                doctor_service
                    .find_by_id(appt.doctor_id)
                    .map(|doc| {
                        BillableAppointment {
                            appointment: appt,
                            doctor: doc,
                        }
                        .calculate_fee()
                    })
                    .unwrap_or(0.0)
            })
            .fold(0.0, |acc, fee| acc + fee)
    }

    /// Returns all appointments scheduled for a specific date (`YYYY-MM-DD`), sorted by time.
    pub fn daily_appointment_report(&self, date: &str) -> Vec<&Appointment> {
        let target = date.trim();
        let mut daily: Vec<&Appointment> = self
            .appointments
            .iter()
            .filter(|a| a.appointment_date == target)
            .collect();
        sort_appointments_chronologically(&mut daily);
        daily
    }

    /// Generates per-doctor appointment counts and completed-consultation revenue using iterators.
    pub fn doctor_wise_statistics(
        &self,
        doctor_service: &DoctorService,
    ) -> Vec<DoctorAppointmentStats> {
        doctor_service
            .get_all_doctors()
            .iter()
            .map(|doctor| {
                let doc_appts: Vec<&Appointment> = self
                    .appointments
                    .iter()
                    .filter(|a| a.doctor_id == doctor.doctor_id)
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

                let total_revenue = doc_appts
                    .iter()
                    .filter(|a| a.status == AppointmentStatus::Completed)
                    .map(|appt| {
                        BillableAppointment {
                            appointment: appt,
                            doctor,
                        }
                        .calculate_fee()
                    })
                    .fold(0.0, |acc, fee| acc + fee);

                DoctorAppointmentStats {
                    doctor_id: doctor.doctor_id,
                    doctor_name: doctor.name.clone(),
                    specialization: doctor.specialization.clone(),
                    total_appointments: doc_appts.len(),
                    scheduled_count,
                    completed_count,
                    cancelled_count,
                    total_revenue,
                }
            })
            .collect()
    }

    /// Prints a formatted report of completed and cancelled appointments along with revenue.
    pub fn display_completed_and_cancelled_report(&self, doctor_service: &DoctorService) {
        let (completed, cancelled) = self.completed_and_cancelled_report();
        let total_revenue = self.calculate_total_revenue(doctor_service);

        println!("\n=== Completed & Cancelled Appointments Report ===");
        println!("Completed Appointments ({}):", completed.len());
        if completed.is_empty() {
            println!("  None");
        } else {
            for appt in &completed {
                appt.display_info();
            }
        }

        println!("\nCancelled Appointments ({}):", cancelled.len());
        if cancelled.is_empty() {
            println!("  None");
        } else {
            for appt in &cancelled {
                appt.display_info();
            }
        }

        println!("\nTotal Completed Appointments: {}", completed.len());
        println!("Total Consultation Revenue: ${:.2}", total_revenue);
    }

    /// Prints a daily appointment report for the given `YYYY-MM-DD` date.
    pub fn display_daily_report(&self, date: &str) {
        let daily = self.daily_appointment_report(date);
        println!(
            "\n=== Daily Appointment Report for {} ({}) ===",
            date.trim(),
            daily.len()
        );
        if daily.is_empty() {
            println!("No appointments recorded for {}.", date.trim());
        } else {
            for appt in daily {
                appt.display_info();
            }
        }
    }

    /// Prints doctor-wise appointment counts and revenue statistics.
    pub fn display_doctor_wise_statistics(&self, doctor_service: &DoctorService) {
        let stats = self.doctor_wise_statistics(doctor_service);
        println!("\n=== Doctor-Wise Appointment Statistics ===");
        if stats.is_empty() {
            println!("No doctors registered.");
            return;
        }
        for s in stats {
            println!(
                "{} (ID: {}, {}) | Total: {} | Scheduled: {} | Completed: {} | Cancelled: {} | Revenue: ${:.2}",
                s.doctor_name,
                s.doctor_id,
                s.specialization,
                s.total_appointments,
                s.scheduled_count,
                s.completed_count,
                s.cancelled_count,
                s.total_revenue
            );
        }
    }

    fn is_slot_occupied(
        &self,
        doctor_id: u32,
        date: &str,
        time: &str,
        exclude_appointment_id: Option<u32>,
    ) -> bool {
        self.appointments.iter().any(|a| {
            Some(a.appointment_id) != exclude_appointment_id
                && a.doctor_id == doctor_id
                && a.appointment_date == date
                && a.appointment_time == time
                && a.status != AppointmentStatus::Cancelled
        })
    }
}

fn sort_appointments_chronologically(items: &mut Vec<&Appointment>) {
    items.sort_by(|a, b| {
        a.appointment_date
            .cmp(&b.appointment_date)
            .then_with(|| a.appointment_time.cmp(&b.appointment_time))
            .then_with(|| a.appointment_id.cmp(&b.appointment_id))
    });
}
