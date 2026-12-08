//! Appointment operations and reports. This is where the booking rules and
//! the status state machine live:
//!
//! ```text
//! Scheduled --complete--> Completed   (final)
//! Scheduled --cancel----> Cancelled   (final, frees the slot)
//! Scheduled --reschedule-> Scheduled  (new date/time)
//! ```

use crate::errors::HospitalError;
use crate::models::{Appointment, AppointmentStatus, PatientStatus};
use crate::storage::{Storage, find_by_id, find_by_id_mut};
use crate::traits::{Calculable, Validatable};

impl Storage {
    /// Books `appt` after checking every rule, in the order a receptionist
    /// would: is the input sane, is the ID free, is the patient active, is the
    /// doctor available, is the slot open. The first failure wins.
    ///
    /// # Errors
    /// `Invalid`, `DuplicateId`, `PatientNotFound`, `PatientInactive`,
    /// `DoctorNotFound`, `DoctorUnavailable` or `SlotAlreadyBooked`.
    pub fn book_appointment(&mut self, appt: Appointment) -> Result<(), HospitalError> {
        appt.validate()?;
        if self.appointment(appt.appointment_id).is_some() {
            return Err(HospitalError::DuplicateId(appt.appointment_id));
        }
        let patient = self
            .patient(appt.patient_id)
            .ok_or(HospitalError::PatientNotFound)?;
        if patient.status != PatientStatus::Active {
            return Err(HospitalError::PatientInactive);
        }
        self.check_doctor_slot(&appt)?;
        // A new booking is always Scheduled, whatever status the caller put on it.
        self.appointments.push(Appointment {
            status: AppointmentStatus::Scheduled,
            ..appt
        });
        Ok(())
    }

    /// Checks that `appt`'s doctor exists and is available, and that no other
    /// appointment holds the same doctor/date/time. Cancelled appointments don't
    /// count, which is how cancelling releases the slot. Completed ones still
    /// count, since that slot really was used. `appt` itself is skipped, so
    /// rescheduling to its own current slot isn't reported as a clash.
    fn check_doctor_slot(&self, appt: &Appointment) -> Result<(), HospitalError> {
        let doctor = self
            .doctor(appt.doctor_id)
            .ok_or(HospitalError::DoctorNotFound)?;
        if !doctor.availability {
            return Err(HospitalError::DoctorUnavailable);
        }
        let taken = self.appointments.iter().any(|a| {
            a.appointment_id != appt.appointment_id
                && a.doctor_id == appt.doctor_id
                && a.status != AppointmentStatus::Cancelled
                && a.appointment_date == appt.appointment_date
                && a.appointment_time == appt.appointment_time
        });
        if taken {
            Err(HospitalError::SlotAlreadyBooked)
        } else {
            Ok(())
        }
    }

    pub fn appointments(&self) -> &[Appointment] {
        &self.appointments
    }

    pub fn appointment(&self, id: u32) -> Option<&Appointment> {
        find_by_id(&self.appointments, id, |a| a.appointment_id)
    }

    /// One patient's full history in booking order. That covers "search by patient" too.
    pub fn appointments_for_patient(&self, patient_id: u32) -> Vec<&Appointment> {
        self.appointments
            .iter()
            .filter(|a| a.patient_id == patient_id)
            .collect()
    }

    /// One doctor's full history in booking order.
    pub fn appointments_for_doctor(&self, doctor_id: u32) -> Vec<&Appointment> {
        self.appointments
            .iter()
            .filter(|a| a.doctor_id == doctor_id)
            .collect()
    }

    /// Moves a scheduled appointment to a new date/time. I build the moved copy
    /// first and only write it back once every check passes, so a failed
    /// reschedule leaves the original untouched.
    ///
    /// # Errors
    /// `AppointmentNotFound`, `InvalidAppointment` (not Scheduled), `Invalid`
    /// (bad date/time), `DoctorUnavailable` or `SlotAlreadyBooked`.
    pub fn reschedule_appointment(
        &mut self,
        id: u32,
        date: &str,
        time: &str,
    ) -> Result<(), HospitalError> {
        let current = self
            .appointment(id)
            .ok_or(HospitalError::AppointmentNotFound)?;
        if current.status != AppointmentStatus::Scheduled {
            return Err(HospitalError::InvalidAppointment);
        }
        let moved = Appointment {
            appointment_date: date.trim().into(),
            appointment_time: time.trim().into(),
            ..current.clone()
        };
        moved.validate()?;
        self.check_doctor_slot(&moved)?;
        // The lookup can't miss: I found this ID above and nothing removes records.
        if let Some(stored) = find_by_id_mut(&mut self.appointments, id, |a| a.appointment_id) {
            *stored = moved;
        }
        Ok(())
    }

    /// # Errors
    /// `AppointmentNotFound`, or `InvalidAppointment` if it's already Completed or Cancelled.
    pub fn cancel_appointment(&mut self, id: u32) -> Result<(), HospitalError> {
        self.finish(id, AppointmentStatus::Cancelled)
    }

    /// # Errors
    /// `AppointmentNotFound`, or `InvalidAppointment` if it's already Completed or Cancelled.
    pub fn complete_appointment(&mut self, id: u32) -> Result<(), HospitalError> {
        self.finish(id, AppointmentStatus::Completed)
    }

    /// The one place that changes status. Only `Scheduled` can move, so this
    /// single check covers both "a completed visit can't be cancelled" and "a
    /// cancelled visit can't be completed".
    fn finish(&mut self, id: u32, to: AppointmentStatus) -> Result<(), HospitalError> {
        let appt = find_by_id_mut(&mut self.appointments, id, |a| a.appointment_id)
            .ok_or(HospitalError::AppointmentNotFound)?;
        if appt.status != AppointmentStatus::Scheduled {
            return Err(HospitalError::InvalidAppointment);
        }
        appt.status = to;
        Ok(())
    }

    /// Every appointment in the given status, e.g. all `Cancelled` ones for the report.
    pub fn appointments_by_status(&self, status: AppointmentStatus) -> Vec<&Appointment> {
        self.appointments
            .iter()
            .filter(|a| a.status == status)
            .collect()
    }

    /// Sum of doctor fees over completed appointments only. `filter_map` never
    /// drops anything, because doctors can't be deleted, but it saves me an `unwrap`.
    // shortcut: uses the doctor's *current* fee, so editing a fee re-prices past visits; store the fee on the appointment if that matters.
    pub fn total_revenue(&self) -> f64 {
        self.appointments
            .iter()
            .filter(|a| a.status == AppointmentStatus::Completed)
            .filter_map(|a| self.doctor(a.doctor_id))
            .map(|d| d.calculate_fee())
            .fold(0.0, |total, fee| total + fee)
    }

    /// Everything on one date, earliest first. String order works as time order
    /// because validation forces zero-padded `HH:MM`.
    pub fn daily_report(&self, date: &str) -> Vec<&Appointment> {
        let date = date.trim();
        let mut day: Vec<&Appointment> = self
            .appointments
            .iter()
            .filter(|a| a.appointment_date == date)
            .collect();
        day.sort_by(|a, b| a.appointment_time.cmp(&b.appointment_time));
        day
    }
}
