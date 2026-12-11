use crate::errors::{HospitalError, HospitalResult};
use crate::models::{Appointment, AppointmentStatus, PatientStatus};
use crate::storage::{find_by_id, HospitalStorage};
use crate::traits::{Calculable, Validatable};

/// Business operations for booking, updating, and querying appointments.
pub struct AppointmentService;

impl AppointmentService {
    /// Books a new appointment while enforcing all mandatory hospital business rules.
    pub fn book_appointment(
        storage: &mut HospitalStorage,
        mut appointment: Appointment,
    ) -> HospitalResult<&Appointment> {
        appointment.appointment_date = appointment.appointment_date.trim().to_string();
        appointment.appointment_time = appointment.appointment_time.trim().to_string();
        appointment.status = AppointmentStatus::Scheduled;

        // 1. Validate fields and date/time formats before checking cross-entity rules.
        appointment.validate()?;

        // 2. Enforce unique appointment ID.
        if find_by_id(storage.appointments(), appointment.appointment_id, |a| {
            a.appointment_id
        })
        .is_some()
        {
            return Err(HospitalError::DuplicateAppointmentId(
                appointment.appointment_id,
            ));
        }

        // 3. Patient must exist and be Active.
        let patient = storage
            .get_patient(appointment.patient_id)
            .ok_or(HospitalError::PatientNotFound(appointment.patient_id))?;
        if patient.status != PatientStatus::Active {
            return Err(HospitalError::PatientInactive(appointment.patient_id));
        }

        // 4. Doctor must exist and be available.
        let doctor = storage
            .get_doctor(appointment.doctor_id)
            .ok_or(HospitalError::DoctorNotFound(appointment.doctor_id))?;
        if !doctor.availability {
            return Err(HospitalError::DoctorUnavailable(appointment.doctor_id));
        }

        // 5. Doctor cannot have two non-cancelled appointments in the same date/time slot.
        if Self::is_slot_occupied(
            storage,
            appointment.doctor_id,
            &appointment.appointment_date,
            &appointment.appointment_time,
            None,
        ) {
            return Err(HospitalError::SlotAlreadyBooked {
                doctor_id: appointment.doctor_id,
                date: appointment.appointment_date,
                time: appointment.appointment_time,
            });
        }

        storage.appointments_mut().push(appointment);
        if let Err(err) = storage.persist() {
            storage.appointments_mut().pop();
            return Err(err);
        }
        Ok(storage
            .appointments()
            .last()
            .expect("appointment was just pushed"))
    }

    /// Returns all appointments in insertion order.
    pub fn get_all_appointments(storage: &HospitalStorage) -> &[Appointment] {
        storage.appointments()
    }

    /// Returns all appointments sorted chronologically by date, time, and appointment ID.
    pub fn get_appointments_sorted(storage: &HospitalStorage) -> Vec<&Appointment> {
        let mut sorted: Vec<&Appointment> = storage.appointments().iter().collect();
        sorted.sort_by(|a, b| {
            a.appointment_date
                .cmp(&b.appointment_date)
                .then_with(|| a.appointment_time.cmp(&b.appointment_time))
                .then_with(|| a.appointment_id.cmp(&b.appointment_id))
        });
        sorted
    }

    /// Searches for an appointment by ID using the generic `find_by_id` helper.
    pub fn find_appointment_by_id(
        storage: &HospitalStorage,
        appointment_id: u32,
    ) -> Option<&Appointment> {
        find_by_id(storage.appointments(), appointment_id, |a| a.appointment_id)
    }

    /// Returns all appointments associated with a patient ID.
    pub fn search_by_patient_id(storage: &HospitalStorage, patient_id: u32) -> Vec<&Appointment> {
        storage
            .appointments()
            .iter()
            .filter(|a| a.patient_id == patient_id)
            .collect()
    }

    /// Returns all appointments associated with a doctor ID.
    pub fn search_by_doctor_id(storage: &HospitalStorage, doctor_id: u32) -> Vec<&Appointment> {
        storage
            .appointments()
            .iter()
            .filter(|a| a.doctor_id == doctor_id)
            .collect()
    }

    /// Returns chronological appointment history for an existing patient.
    pub fn get_patient_history(
        storage: &HospitalStorage,
        patient_id: u32,
    ) -> HospitalResult<Vec<&Appointment>> {
        if storage.get_patient(patient_id).is_none() {
            return Err(HospitalError::PatientNotFound(patient_id));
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

    /// Returns chronological appointment history for an existing doctor.
    pub fn get_doctor_history(
        storage: &HospitalStorage,
        doctor_id: u32,
    ) -> HospitalResult<Vec<&Appointment>> {
        if storage.get_doctor(doctor_id).is_none() {
            return Err(HospitalError::DoctorNotFound(doctor_id));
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

    /// Reschedules a scheduled appointment after validating the new date/time and slot availability.
    pub fn reschedule_appointment(
        storage: &mut HospitalStorage,
        appointment_id: u32,
        new_date: impl Into<String>,
        new_time: impl Into<String>,
    ) -> HospitalResult<&Appointment> {
        let existing = storage
            .get_appointment(appointment_id)
            .ok_or(HospitalError::AppointmentNotFound(appointment_id))?
            .clone();

        if existing.status != AppointmentStatus::Scheduled {
            return Err(HospitalError::InvalidAppointment(format!(
                "Only scheduled appointments can be rescheduled (current status: {}).",
                existing.status
            )));
        }

        let trimmed_date = new_date.into().trim().to_string();
        let trimmed_time = new_time.into().trim().to_string();

        let candidate = Appointment {
            appointment_date: trimmed_date.clone(),
            appointment_time: trimmed_time.clone(),
            ..existing
        };
        candidate.validate()?;

        if Self::is_slot_occupied(
            storage,
            candidate.doctor_id,
            &candidate.appointment_date,
            &candidate.appointment_time,
            Some(appointment_id),
        ) {
            return Err(HospitalError::SlotAlreadyBooked {
                doctor_id: candidate.doctor_id,
                date: trimmed_date,
                time: trimmed_time,
            });
        }

        // Apply mutation only after every validation and conflict check has succeeded.
        let target = storage
            .get_appointment_mut(appointment_id)
            .ok_or(HospitalError::AppointmentNotFound(appointment_id))?;
        let previous_date = target.appointment_date.clone();
        let previous_time = target.appointment_time.clone();
        target.appointment_date = candidate.appointment_date;
        target.appointment_time = candidate.appointment_time;

        if let Err(err) = storage.persist() {
            if let Some(record) = storage.get_appointment_mut(appointment_id) {
                record.appointment_date = previous_date;
                record.appointment_time = previous_time;
            }
            return Err(err);
        }

        storage
            .get_appointment(appointment_id)
            .ok_or(HospitalError::AppointmentNotFound(appointment_id))
    }

    /// Cancels a scheduled appointment, releasing the doctor's time slot.
    pub fn cancel_appointment(
        storage: &mut HospitalStorage,
        appointment_id: u32,
    ) -> HospitalResult<&Appointment> {
        let appointment = storage
            .get_appointment_mut(appointment_id)
            .ok_or(HospitalError::AppointmentNotFound(appointment_id))?;

        match appointment.status {
            AppointmentStatus::Scheduled => {
                appointment.status = AppointmentStatus::Cancelled;
                if let Err(err) = storage.persist() {
                    if let Some(record) = storage.get_appointment_mut(appointment_id) {
                        record.status = AppointmentStatus::Scheduled;
                    }
                    return Err(err);
                }
                storage
                    .get_appointment(appointment_id)
                    .ok_or(HospitalError::AppointmentNotFound(appointment_id))
            }
            AppointmentStatus::Completed => Err(HospitalError::InvalidAppointment(
                "A completed appointment cannot be cancelled.".to_string(),
            )),
            AppointmentStatus::Cancelled => Err(HospitalError::InvalidAppointment(
                "Appointment is already cancelled.".to_string(),
            )),
        }
    }

    /// Marks a scheduled appointment as completed.
    pub fn complete_appointment(
        storage: &mut HospitalStorage,
        appointment_id: u32,
    ) -> HospitalResult<&Appointment> {
        let appointment = storage
            .get_appointment_mut(appointment_id)
            .ok_or(HospitalError::AppointmentNotFound(appointment_id))?;

        match appointment.status {
            AppointmentStatus::Scheduled => {
                appointment.status = AppointmentStatus::Completed;
                if let Err(err) = storage.persist() {
                    if let Some(record) = storage.get_appointment_mut(appointment_id) {
                        record.status = AppointmentStatus::Scheduled;
                    }
                    return Err(err);
                }
                storage
                    .get_appointment(appointment_id)
                    .ok_or(HospitalError::AppointmentNotFound(appointment_id))
            }
            AppointmentStatus::Cancelled => Err(HospitalError::InvalidAppointment(
                "A cancelled appointment cannot be completed.".to_string(),
            )),
            AppointmentStatus::Completed => Err(HospitalError::InvalidAppointment(
                "Appointment is already completed.".to_string(),
            )),
        }
    }

    /// Calculates the consultation fee for an appointment using the associated doctor's `Calculable` impl.
    pub fn calculate_appointment_fee(
        storage: &HospitalStorage,
        appointment_id: u32,
    ) -> HospitalResult<f64> {
        let appointment = storage
            .get_appointment(appointment_id)
            .ok_or(HospitalError::AppointmentNotFound(appointment_id))?;
        let doctor = storage
            .get_doctor(appointment.doctor_id)
            .ok_or(HospitalError::DoctorNotFound(appointment.doctor_id))?;

        Ok(doctor.calculate_fee())
    }

    /// Checks whether a doctor already has a non-cancelled appointment at the given date and time.
    fn is_slot_occupied(
        storage: &HospitalStorage,
        doctor_id: u32,
        date: &str,
        time: &str,
        exclude_appointment_id: Option<u32>,
    ) -> bool {
        storage.appointments().iter().any(|existing| {
            existing.doctor_id == doctor_id
                && existing.occupies_slot()
                && existing.appointment_date == date
                && existing.appointment_time == time
                && exclude_appointment_id != Some(existing.appointment_id)
        })
    }
}
