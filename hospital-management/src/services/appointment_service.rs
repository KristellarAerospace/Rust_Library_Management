use crate::errors::HospitalError;
use crate::models::{Appointment, AppointmentStatus, BillableAppointment, PatientStatus};
use crate::storage::{HospitalStorage, find_by_id, find_by_id_mut};
use crate::traits::{Calculable, Validatable};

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

pub fn book_appointment(
    storage: &mut HospitalStorage,
    appointment: Appointment,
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

    let slot_taken = storage.appointments.iter().any(|existing| {
        existing.doctor_id == appointment.doctor_id
            && existing.appointment_date == appointment.appointment_date
            && existing.appointment_time == appointment.appointment_time
            && existing.status != AppointmentStatus::Cancelled
    });

    if slot_taken {
        return Err(HospitalError::SlotAlreadyBooked);
    }

    storage.appointments.push(appointment);
    Ok(())
}

pub fn get_all_appointments(storage: &HospitalStorage) -> &[Appointment] {
    &storage.appointments
}

pub fn get_appointments_sorted_by_datetime(storage: &HospitalStorage) -> Vec<&Appointment> {
    let mut sorted: Vec<&Appointment> = storage.appointments.iter().collect();
    sorted.sort_by(|a, b| {
        a.appointment_date
            .cmp(&b.appointment_date)
            .then_with(|| a.appointment_time.cmp(&b.appointment_time))
            .then_with(|| a.appointment_id.cmp(&b.appointment_id))
    });
    sorted
}

pub fn search_appointment_by_id(
    storage: &HospitalStorage,
    appointment_id: u32,
) -> Option<&Appointment> {
    find_by_id(&storage.appointments, appointment_id, |a| a.appointment_id)
}

pub fn search_appointments_by_patient(
    storage: &HospitalStorage,
    patient_id: u32,
) -> Vec<&Appointment> {
    storage
        .appointments
        .iter()
        .filter(|a| a.patient_id == patient_id)
        .collect()
}

pub fn search_appointments_by_doctor(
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
    if new_date.trim().is_empty() {
        return Err(HospitalError::ValidationError(String::from(
            "Appointment date cannot be empty.",
        )));
    }
    if new_time.trim().is_empty() {
        return Err(HospitalError::ValidationError(String::from(
            "Appointment time cannot be empty.",
        )));
    }

    let (doctor_id, status) =
        find_by_id(&storage.appointments, appointment_id, |a| a.appointment_id)
            .map(|a| (a.doctor_id, a.status))
            .ok_or(HospitalError::AppointmentNotFound)?;

    if status != AppointmentStatus::Scheduled {
        return Err(HospitalError::InvalidAppointment);
    }

    let doctor = find_by_id(&storage.doctors, doctor_id, |d| d.doctor_id)
        .ok_or(HospitalError::DoctorNotFound)?;

    if !doctor.availability {
        return Err(HospitalError::DoctorUnavailable);
    }

    let slot_taken = storage.appointments.iter().any(|existing| {
        existing.appointment_id != appointment_id
            && existing.doctor_id == doctor_id
            && existing.appointment_date == new_date
            && existing.appointment_time == new_time
            && existing.status != AppointmentStatus::Cancelled
    });

    if slot_taken {
        return Err(HospitalError::SlotAlreadyBooked);
    }

    let target = find_by_id_mut(&mut storage.appointments, appointment_id, |a| {
        a.appointment_id
    })
    .ok_or(HospitalError::AppointmentNotFound)?;
    target.appointment_date = new_date;
    target.appointment_time = new_time;
    Ok(())
}

pub fn cancel_appointment(
    storage: &mut HospitalStorage,
    appointment_id: u32,
) -> Result<(), HospitalError> {
    let appointment = find_by_id_mut(&mut storage.appointments, appointment_id, |a| {
        a.appointment_id
    })
    .ok_or(HospitalError::AppointmentNotFound)?;

    match appointment.status {
        AppointmentStatus::Scheduled => {
            appointment.status = AppointmentStatus::Cancelled;
            Ok(())
        }
        AppointmentStatus::Completed | AppointmentStatus::Cancelled => {
            Err(HospitalError::InvalidAppointment)
        }
    }
}

pub fn complete_appointment(
    storage: &mut HospitalStorage,
    appointment_id: u32,
) -> Result<(), HospitalError> {
    let appointment = find_by_id_mut(&mut storage.appointments, appointment_id, |a| {
        a.appointment_id
    })
    .ok_or(HospitalError::AppointmentNotFound)?;

    match appointment.status {
        AppointmentStatus::Scheduled => {
            appointment.status = AppointmentStatus::Completed;
            Ok(())
        }
        AppointmentStatus::Completed | AppointmentStatus::Cancelled => {
            Err(HospitalError::InvalidAppointment)
        }
    }
}

pub fn get_completed_and_cancelled_appointments(storage: &HospitalStorage) -> Vec<&Appointment> {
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

pub fn count_completed_appointments(storage: &HospitalStorage) -> usize {
    storage
        .appointments
        .iter()
        .filter(|a| a.status == AppointmentStatus::Completed)
        .count()
}

pub fn get_cancelled_appointments(storage: &HospitalStorage) -> Vec<&Appointment> {
    storage
        .appointments
        .iter()
        .filter(|a| a.status == AppointmentStatus::Cancelled)
        .collect()
}

pub fn get_billable_appointments(storage: &HospitalStorage) -> Vec<BillableAppointment> {
    storage
        .appointments
        .iter()
        .map(|appt| {
            let fee = find_by_id(&storage.doctors, appt.doctor_id, |d| d.doctor_id)
                .map(Calculable::calculate_fee)
                .unwrap_or(0.0);
            BillableAppointment::new(appt.clone(), fee)
        })
        .collect()
}

pub fn calculate_total_completed_revenue(storage: &HospitalStorage) -> f64 {
    storage
        .appointments
        .iter()
        .filter(|a| a.status == AppointmentStatus::Completed)
        .map(|a| {
            let fee = find_by_id(&storage.doctors, a.doctor_id, |d| d.doctor_id)
                .map(Calculable::calculate_fee)
                .unwrap_or(0.0);
            BillableAppointment::new(a.clone(), fee).calculate_fee()
        })
        .fold(0.0, |acc, fee| acc + fee)
}

pub fn get_daily_appointment_report<'a>(
    storage: &'a HospitalStorage,
    date: &str,
) -> Vec<&'a Appointment> {
    let target_date = date.trim();
    storage
        .appointments
        .iter()
        .filter(|a| a.appointment_date == target_date)
        .collect()
}

pub fn get_doctor_appointment_stats(storage: &HospitalStorage) -> Vec<DoctorAppointmentStats> {
    storage
        .doctors
        .iter()
        .map(|doctor| {
            let doctor_appts: Vec<&Appointment> = storage
                .appointments
                .iter()
                .filter(|a| a.doctor_id == doctor.doctor_id)
                .collect();

            let scheduled_count = doctor_appts
                .iter()
                .filter(|a| a.status == AppointmentStatus::Scheduled)
                .count();
            let completed_count = doctor_appts
                .iter()
                .filter(|a| a.status == AppointmentStatus::Completed)
                .count();
            let cancelled_count = doctor_appts
                .iter()
                .filter(|a| a.status == AppointmentStatus::Cancelled)
                .count();
            let completed_revenue = doctor_appts
                .iter()
                .filter(|a| a.status == AppointmentStatus::Completed)
                .map(|_| doctor.calculate_fee())
                .fold(0.0, |acc, fee| acc + fee);

            DoctorAppointmentStats {
                doctor_id: doctor.doctor_id,
                doctor_name: doctor.name.clone(),
                specialization: doctor.specialization.clone(),
                total_appointments: doctor_appts.len(),
                scheduled_count,
                completed_count,
                cancelled_count,
                completed_revenue,
            }
        })
        .collect()
}
