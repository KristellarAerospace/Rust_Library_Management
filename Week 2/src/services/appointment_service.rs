use crate::errors::HospitalError;
use crate::models::appointment::{
    status_filter, Appointment, AppointmentDetail, AppointmentStatus,
};
use crate::services::doctor_service::DoctorService;
use crate::services::patient_service::PatientService;
use crate::storage::{InMemoryRepository, Repository};
use crate::traits::{Calculable, Validatable};

pub struct AppointmentService {
    repo: InMemoryRepository<Appointment>,
}

impl AppointmentService {
    pub fn new() -> AppointmentService {
        AppointmentService {
            repo: InMemoryRepository::new(),
        }
    }

    pub fn book(
        &mut self,
        appointment: Appointment,
        patients: &PatientService,
        doctors: &DoctorService,
    ) -> Result<(), HospitalError> {
        appointment.validate()?;

        if self.repo.contains(appointment.appointment_id) {
            return Err(HospitalError::DuplicateAppointmentId(
                appointment.appointment_id,
            ));
        }

        let patient = patients
            .find(appointment.patient_id)
            .ok_or(HospitalError::PatientNotFound(appointment.patient_id))?;
        if !patient.is_active() {
            return Err(HospitalError::PatientInactive(appointment.patient_id));
        }

        let doctor = doctors
            .find(appointment.doctor_id)
            .ok_or(HospitalError::DoctorNotFound(appointment.doctor_id))?;
        if !doctor.availability {
            return Err(HospitalError::DoctorUnavailable(appointment.doctor_id));
        }

        if self.is_slot_taken(
            appointment.doctor_id,
            &appointment.appointment_date,
            &appointment.appointment_time,
            None,
        ) {
            return Err(HospitalError::SlotAlreadyBooked {
                doctor_id: appointment.doctor_id,
                date: appointment.appointment_date.clone(),
                time: appointment.appointment_time.clone(),
            });
        }

        self.repo
            .add(appointment)
            .map_err(|rejected| HospitalError::DuplicateAppointmentId(rejected.appointment_id))
    }

    pub fn is_slot_taken(
        &self,
        doctor_id: u32,
        date: &str,
        time: &str,
        ignore_id: Option<u32>,
    ) -> bool {
        self.repo.all().iter().any(|a| {
            a.doctor_id == doctor_id
                && a.status != AppointmentStatus::Cancelled
                && a.appointment_date == date
                && a.appointment_time == time
                && Some(a.appointment_id) != ignore_id
        })
    }

    pub fn reschedule(
        &mut self,
        appointment_id: u32,
        new_date: &str,
        new_time: &str,
    ) -> Result<(), HospitalError> {
        let current = self
            .repo
            .get(appointment_id)
            .ok_or(HospitalError::AppointmentNotFound(appointment_id))?;

        if current.status != AppointmentStatus::Scheduled {
            return Err(HospitalError::InvalidAppointment(format!(
                "Only a scheduled appointment can be rescheduled; appointment {} is {}.",
                appointment_id, current.status
            )));
        }

        let mut updated = current.clone();
        updated.appointment_date = new_date.trim().to_string();
        updated.appointment_time = new_time.trim().to_string();
        updated.validate()?;

        if self.is_slot_taken(
            updated.doctor_id,
            &updated.appointment_date,
            &updated.appointment_time,
            Some(appointment_id),
        ) {
            return Err(HospitalError::SlotAlreadyBooked {
                doctor_id: updated.doctor_id,
                date: updated.appointment_date,
                time: updated.appointment_time,
            });
        }

        match self.repo.get_mut(appointment_id) {
            Some(slot) => {
                *slot = updated;
                Ok(())
            }
            None => Err(HospitalError::AppointmentNotFound(appointment_id)),
        }
    }

    pub fn cancel(&mut self, appointment_id: u32) -> Result<(), HospitalError> {
        let appointment = self
            .repo
            .get_mut(appointment_id)
            .ok_or(HospitalError::AppointmentNotFound(appointment_id))?;

        match appointment.status {
            AppointmentStatus::Scheduled => {
                appointment.status = AppointmentStatus::Cancelled;
                Ok(())
            }
            AppointmentStatus::Completed => Err(HospitalError::InvalidAppointment(format!(
                "Appointment {} is already completed and cannot be cancelled.",
                appointment_id
            ))),
            AppointmentStatus::Cancelled => Err(HospitalError::InvalidAppointment(format!(
                "Appointment {} is already cancelled.",
                appointment_id
            ))),
        }
    }

    pub fn complete(&mut self, appointment_id: u32) -> Result<(), HospitalError> {
        let appointment = self
            .repo
            .get_mut(appointment_id)
            .ok_or(HospitalError::AppointmentNotFound(appointment_id))?;

        match appointment.status {
            AppointmentStatus::Scheduled => {
                appointment.status = AppointmentStatus::Completed;
                Ok(())
            }
            AppointmentStatus::Cancelled => Err(HospitalError::InvalidAppointment(format!(
                "Appointment {} is cancelled and cannot be completed.",
                appointment_id
            ))),
            AppointmentStatus::Completed => Err(HospitalError::InvalidAppointment(format!(
                "Appointment {} is already completed.",
                appointment_id
            ))),
        }
    }

    pub fn all(&self) -> &[Appointment] {
        self.repo.all()
    }

    pub fn find(&self, appointment_id: u32) -> Option<&Appointment> {
        self.repo.get(appointment_id)
    }

    pub fn by_patient(&self, patient_id: u32) -> Vec<&Appointment> {
        self.repo
            .all()
            .iter()
            .filter(|a| a.patient_id == patient_id)
            .collect()
    }

    pub fn by_doctor(&self, doctor_id: u32) -> Vec<&Appointment> {
        self.repo
            .all()
            .iter()
            .filter(|a| a.doctor_id == doctor_id)
            .collect()
    }

    pub fn with_status(&self, status: AppointmentStatus) -> Vec<&Appointment> {
        let matches_status = status_filter(status);
        self.repo
            .all()
            .iter()
            .filter(|appointment| matches_status(*appointment))
            .collect()
    }

    pub fn completed_count(&self) -> usize {
        self.repo
            .all()
            .iter()
            .filter(|a| a.status == AppointmentStatus::Completed)
            .count()
    }

    pub fn detail<'a>(
        appointment: &'a Appointment,
        patients: &'a PatientService,
        doctors: &'a DoctorService,
    ) -> Option<AppointmentDetail<'a>> {
        let patient = patients.find(appointment.patient_id)?;
        let doctor = doctors.find(appointment.doctor_id)?;
        Some(AppointmentDetail {
            appointment,
            patient,
            doctor,
        })
    }

    fn details_where<'a, F>(
        &'a self,
        patients: &'a PatientService,
        doctors: &'a DoctorService,
        keep: F,
    ) -> Vec<AppointmentDetail<'a>>
    where
        F: Fn(&Appointment) -> bool,
    {
        let mut details: Vec<AppointmentDetail<'a>> = self
            .repo
            .all()
            .iter()
            .filter(|a| keep(a))
            .filter_map(|a| AppointmentService::detail(a, patients, doctors))
            .collect();
        details.sort_by(|x, y| {
            let left = (&x.appointment.appointment_date, &x.appointment.appointment_time);
            let right = (&y.appointment.appointment_date, &y.appointment.appointment_time);
            left.cmp(&right)
        });
        details
    }

    pub fn history_for_patient<'a>(
        &'a self,
        patient_id: u32,
        patients: &'a PatientService,
        doctors: &'a DoctorService,
    ) -> Vec<AppointmentDetail<'a>> {
        self.details_where(patients, doctors, |a| a.patient_id == patient_id)
    }

    pub fn history_for_doctor<'a>(
        &'a self,
        doctor_id: u32,
        patients: &'a PatientService,
        doctors: &'a DoctorService,
    ) -> Vec<AppointmentDetail<'a>> {
        self.details_where(patients, doctors, |a| a.doctor_id == doctor_id)
    }

    pub fn total_revenue(&self, patients: &PatientService, doctors: &DoctorService) -> f64 {
        self.repo
            .all()
            .iter()
            .filter(|a| a.status == AppointmentStatus::Completed)
            .filter_map(|a| AppointmentService::detail(a, patients, doctors))
            .map(|detail| detail.calculate_fee())
            .fold(0.0, |total, fee| total + fee)
    }
}

impl Default for AppointmentService {
    fn default() -> Self {
        AppointmentService::new()
    }
}
