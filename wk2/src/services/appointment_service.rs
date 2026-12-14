use super::{DoctorService, PatientService, find_by_id};
use crate::errors::HospitalError;
use crate::models::{Appointment, AppointmentStatus, PatientStatus};
use crate::traits::{Calculable, Validatable};

/// What the caller supplies to book an appointment. The status and fee are set
/// by the service.
#[derive(Debug, Clone)]
pub struct Booking {
    pub appointment_id: u32,
    pub patient_id: u32,
    pub doctor_id: u32,
    pub date: String,
    pub time: String,
}

/// Appointment counts and revenue for one doctor.
#[derive(Debug, Clone, PartialEq)]
pub struct DoctorStats {
    pub doctor_id: u32,
    pub scheduled: usize,
    pub completed: usize,
    pub cancelled: usize,
    pub revenue: f64,
}

#[derive(Debug, Default)]
pub struct AppointmentService {
    appointments: Vec<Appointment>,
}

impl AppointmentService {
    pub fn new() -> Self {
        Self::default()
    }

    /// Books an appointment. The patient and doctor services are only borrowed
    /// to check the rules.
    pub fn book(
        &mut self,
        booking: Booking,
        patients: &PatientService,
        doctors: &DoctorService,
    ) -> Result<(), HospitalError> {
        if self.find(booking.appointment_id).is_some() {
            return Err(HospitalError::DuplicateAppointmentId(
                booking.appointment_id,
            ));
        }
        let fee = check_participants(booking.patient_id, booking.doctor_id, patients, doctors)?;
        let appointment = Appointment {
            appointment_id: booking.appointment_id,
            patient_id: booking.patient_id,
            doctor_id: booking.doctor_id,
            appointment_date: booking.date.trim().to_string(),
            appointment_time: booking.time.trim().to_string(),
            status: AppointmentStatus::Scheduled,
            fee,
        };
        self.insert(appointment)
    }

    /// Adds an already complete record, such as one read from a file, checking
    /// its ID, fields and time slot.
    pub(crate) fn insert(&mut self, appointment: Appointment) -> Result<(), HospitalError> {
        if self.find(appointment.appointment_id).is_some() {
            return Err(HospitalError::DuplicateAppointmentId(
                appointment.appointment_id,
            ));
        }
        appointment.validate().map_err(HospitalError::Validation)?;
        if appointment.status != AppointmentStatus::Cancelled {
            self.check_slot(&appointment)?;
        }
        self.appointments.push(appointment);
        Ok(())
    }

    /// Moves a scheduled appointment to a new date and time.
    pub fn reschedule(
        &mut self,
        id: u32,
        date: &str,
        time: &str,
        patients: &PatientService,
        doctors: &DoctorService,
    ) -> Result<(), HospitalError> {
        // Work on a copy so that a rejected change leaves the original as it was.
        let mut moved = self.scheduled(id, "rescheduled")?.clone();
        check_participants(moved.patient_id, moved.doctor_id, patients, doctors)?;
        moved.appointment_date = date.trim().to_string();
        moved.appointment_time = time.trim().to_string();
        moved.validate().map_err(HospitalError::Validation)?;
        self.check_slot(&moved)?;
        *self.scheduled(id, "rescheduled")? = moved;
        Ok(())
    }

    pub fn cancel(&mut self, id: u32) -> Result<(), HospitalError> {
        self.scheduled(id, "cancelled")?.status = AppointmentStatus::Cancelled;
        Ok(())
    }

    pub fn complete(&mut self, id: u32) -> Result<(), HospitalError> {
        self.scheduled(id, "completed")?.status = AppointmentStatus::Completed;
        Ok(())
    }

    pub fn all(&self) -> &[Appointment] {
        &self.appointments
    }

    pub fn find(&self, id: u32) -> Option<&Appointment> {
        find_by_id(&self.appointments, id, |a| a.appointment_id)
    }

    /// A patient's appointments, oldest first.
    pub fn for_patient(&self, patient_id: u32) -> Vec<&Appointment> {
        self.select(|a| a.patient_id == patient_id)
    }

    /// A doctor's appointments, oldest first.
    pub fn for_doctor(&self, doctor_id: u32) -> Vec<&Appointment> {
        self.select(|a| a.doctor_id == doctor_id)
    }

    pub fn by_status(&self, status: AppointmentStatus) -> Vec<&Appointment> {
        self.select(|a| a.status == status)
    }

    /// Daily report: every appointment on `date`, in time order.
    pub fn on_date(&self, date: &str) -> Vec<&Appointment> {
        let date = date.trim();
        self.select(|a| a.appointment_date == date)
    }

    pub fn sorted_by_schedule(&self) -> Vec<&Appointment> {
        self.select(|_| true)
    }

    pub fn completed_count(&self) -> usize {
        self.by_status(AppointmentStatus::Completed).len()
    }

    /// Revenue from completed appointments.
    pub fn total_revenue(&self) -> f64 {
        revenue(self.appointments.iter())
    }

    /// Statistics for every doctor, including those with no appointments.
    pub fn doctor_stats(&self, doctors: &DoctorService) -> Vec<DoctorStats> {
        doctors
            .all()
            .iter()
            .map(|doctor| {
                let own = self.for_doctor(doctor.doctor_id);
                let count = |status| own.iter().filter(|a| a.status == status).count();
                DoctorStats {
                    doctor_id: doctor.doctor_id,
                    scheduled: count(AppointmentStatus::Scheduled),
                    completed: count(AppointmentStatus::Completed),
                    cancelled: count(AppointmentStatus::Cancelled),
                    revenue: revenue(own.iter().copied()),
                }
            })
            .collect()
    }

    /// The matching appointments in date and time order.
    fn select<P>(&self, predicate: P) -> Vec<&Appointment>
    where
        P: Fn(&Appointment) -> bool,
    {
        let mut found: Vec<&Appointment> =
            self.appointments.iter().filter(|a| predicate(a)).collect();
        // The fixed-width formats sort correctly as text.
        found.sort_by_key(|a| (&a.appointment_date, &a.appointment_time));
        found
    }

    /// Rejects `wanted` if another appointment that still holds its slot has
    /// the same doctor, date and time. Cancelled appointments hold no slot.
    fn check_slot(&self, wanted: &Appointment) -> Result<(), HospitalError> {
        let taken = self.appointments.iter().any(|a| {
            a.appointment_id != wanted.appointment_id
                && a.status != AppointmentStatus::Cancelled
                && a.doctor_id == wanted.doctor_id
                && a.appointment_date == wanted.appointment_date
                && a.appointment_time == wanted.appointment_time
        });
        if taken {
            Err(HospitalError::SlotAlreadyBooked)
        } else {
            Ok(())
        }
    }

    /// The only state from which an appointment can change is `Scheduled`.
    fn scheduled(&mut self, id: u32, action: &str) -> Result<&mut Appointment, HospitalError> {
        let appointment = self
            .appointments
            .iter_mut()
            .find(|a| a.appointment_id == id)
            .ok_or(HospitalError::AppointmentNotFound)?;
        match appointment.status {
            AppointmentStatus::Scheduled => Ok(appointment),
            status => Err(HospitalError::InvalidAppointment(format!(
                "a {} appointment cannot be {action}",
                format!("{status:?}").to_lowercase()
            ))),
        }
    }
}

/// Checks that the patient can attend and the doctor can see them, and returns
/// the doctor's current fee.
fn check_participants(
    patient_id: u32,
    doctor_id: u32,
    patients: &PatientService,
    doctors: &DoctorService,
) -> Result<f64, HospitalError> {
    let patient = patients
        .find(patient_id)
        .ok_or(HospitalError::PatientNotFound)?;
    if patient.status != PatientStatus::Active {
        return Err(HospitalError::PatientInactive);
    }
    let doctor = doctors
        .find(doctor_id)
        .ok_or(HospitalError::DoctorNotFound)?;
    if !doctor.availability {
        return Err(HospitalError::DoctorUnavailable);
    }
    Ok(doctor.calculate_fee())
}

fn revenue<'a>(appointments: impl Iterator<Item = &'a Appointment>) -> f64 {
    appointments
        .filter(|a| a.status == AppointmentStatus::Completed)
        .fold(0.0, |total, a| total + a.calculate_fee())
}
