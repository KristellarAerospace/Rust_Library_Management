
use crate::errors::HospitalError;
use crate::models::{Appointment, AppointmentStatus, PatientStatus};
use crate::storage::{find_by_id, HospitalStorage};
use crate::traits::{Calculable, DisplayInfo, Validatable};

pub struct AppointmentService;

impl AppointmentService {
    // 1. Book a new appointment
    pub fn book_appointment(
        storage: &mut HospitalStorage,
        appointment: Appointment,
    ) -> Result<(), HospitalError> {
        appointment
            .validate()
            .map_err(HospitalError::InvalidInput)?;

        if appointment.status != AppointmentStatus::Scheduled {
            return Err(HospitalError::InvalidAppointment);
        }

        if find_by_id(
            &storage.appointments,
            appointment.appointment_id,
            |a| a.appointment_id,
        )
        .is_some()
        {
            return Err(HospitalError::DuplicateAppointmentId);
        }

        // Verify that the patient exists and is active.
        let patient = find_by_id(
            &storage.patients,
            appointment.patient_id,
            |p| p.patient_id,
        )
        .ok_or(HospitalError::PatientNotFound)?;

        if patient.status != PatientStatus::Active {
            return Err(HospitalError::PatientInactive);
        }

        // Verify that the doctor exists and is available.
        let doctor = find_by_id(
            &storage.doctors,
            appointment.doctor_id,
            |d| d.doctor_id,
        )
        .ok_or(HospitalError::DoctorNotFound)?;

        if !doctor.availability {
            return Err(HospitalError::DoctorUnavailable);
        }

        // Prevent double booking.
        // Only scheduled appointments occupy a time slot.
        let slot_booked = storage.appointments.iter().any(|existing| {
            existing.doctor_id == appointment.doctor_id
                && existing.appointment_date == appointment.appointment_date
                && existing.appointment_time == appointment.appointment_time
                && existing.status == AppointmentStatus::Scheduled
        });

        if slot_booked {
            return Err(HospitalError::SlotAlreadyBooked);
        }

        storage.appointments.push(appointment);

        Ok(())
    }

    // 2. Search appointment by ID
    pub fn search_appointment_by_id(
        storage: &HospitalStorage,
        appointment_id: u32,
    ) -> Option<&Appointment> {
        find_by_id(
            &storage.appointments,
            appointment_id,
            |a| a.appointment_id,
        )
    }

    // 3. Reschedule an existing appointment
    pub fn reschedule_appointment(
        storage: &mut HospitalStorage,
        appointment_id: u32,
        new_date: String,
        new_time: String,
    ) -> Result<(), HospitalError> {
        let position = storage
            .appointments
            .iter()
            .position(|a| a.appointment_id == appointment_id)
            .ok_or(HospitalError::AppointmentNotFound)?;

        let mut updated_appointment = storage.appointments[position].clone();

        // Only scheduled appointments can be rescheduled.
        if updated_appointment.status != AppointmentStatus::Scheduled {
            return Err(HospitalError::InvalidAppointment);
        }

        // Validate the patient.
        let patient = find_by_id(
            &storage.patients,
            updated_appointment.patient_id,
            |p| p.patient_id,
        )
        .ok_or(HospitalError::PatientNotFound)?;

        if patient.status != PatientStatus::Active {
            return Err(HospitalError::PatientInactive);
        }

        // Validate the doctor.
        let doctor = find_by_id(
            &storage.doctors,
            updated_appointment.doctor_id,
            |d| d.doctor_id,
        )
        .ok_or(HospitalError::DoctorNotFound)?;

        if !doctor.availability {
            return Err(HospitalError::DoctorUnavailable);
        }

        updated_appointment.appointment_date = new_date;
        updated_appointment.appointment_time = new_time;

        updated_appointment
            .validate()
            .map_err(HospitalError::InvalidInput)?;

        // Check whether another scheduled appointment occupies
        // the requested slot. Exclude the appointment being updated.
        let slot_booked = storage.appointments.iter().any(|existing| {
            existing.appointment_id != appointment_id
                && existing.doctor_id == updated_appointment.doctor_id
                && existing.appointment_date
                    == updated_appointment.appointment_date
                && existing.appointment_time
                    == updated_appointment.appointment_time
                && existing.status == AppointmentStatus::Scheduled
        });

        if slot_booked {
            return Err(HospitalError::SlotAlreadyBooked);
        }

        storage.appointments[position] = updated_appointment;

        Ok(())
    }

    // 4. Cancel an appointment
    pub fn cancel_appointment(
        storage: &mut HospitalStorage,
        appointment_id: u32,
    ) -> Result<(), HospitalError> {
        let appointment = storage
            .appointments
            .iter_mut()
            .find(|a| a.appointment_id == appointment_id)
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

    // 5. Mark an appointment as completed
    pub fn complete_appointment(
        storage: &mut HospitalStorage,
        appointment_id: u32,
    ) -> Result<(), HospitalError> {
        let appointment = storage
            .appointments
            .iter_mut()
            .find(|a| a.appointment_id == appointment_id)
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

    // 6. Get all appointments for a particular patient
    pub fn get_patient_appointments(
        storage: &HospitalStorage,
        patient_id: u32,
    ) -> Vec<&Appointment> {
        storage
            .appointments
            .iter()
            .filter(|a| a.patient_id == patient_id)
            .collect()
    }

    // 7. Get all appointments for a particular doctor
    pub fn get_doctor_appointments(
        storage: &HospitalStorage,
        doctor_id: u32,
    ) -> Vec<&Appointment> {
        storage
            .appointments
            .iter()
            .filter(|a| a.doctor_id == doctor_id)
            .collect()
    }

    // 8. Get all completed appointments
    pub fn get_completed_appointments(
        storage: &HospitalStorage,
    ) -> Vec<&Appointment> {
        storage
            .appointments
            .iter()
            .filter(|a| a.status == AppointmentStatus::Completed)
            .collect()
    }

    // 9. Get all cancelled appointments
    pub fn get_cancelled_appointments(
        storage: &HospitalStorage,
    ) -> Vec<&Appointment> {
        storage
            .appointments
            .iter()
            .filter(|a| a.status == AppointmentStatus::Cancelled)
            .collect()
    }

    // 10. Get all scheduled appointments
    pub fn get_scheduled_appointments(
        storage: &HospitalStorage,
    ) -> Vec<&Appointment> {
        storage
            .appointments
            .iter()
            .filter(|a| a.status == AppointmentStatus::Scheduled)
            .collect()
    }

    // 11. Count completed appointments
    pub fn count_completed_appointments(
        storage: &HospitalStorage,
    ) -> usize {
        storage
            .appointments
            .iter()
            .filter(|a| a.status == AppointmentStatus::Completed)
            .count()
    }

    // 12. Calculate total revenue from completed appointments.
    // Uses fold() to accumulate consultation fees.
    pub fn calculate_total_revenue(
        storage: &HospitalStorage,
    ) -> f64 {
        Self::get_completed_appointments(storage)
            .iter()
            .fold(0.0, |total, appointment| {
                let fee = storage
                    .doctors
                    .iter()
                    .find(|d| d.doctor_id == appointment.doctor_id)
                    .map(|doctor| doctor.calculate_fee())
                    .unwrap_or(0.0);

                total + fee
            })
    }

    // 13. Get appointments for a particular date
    pub fn get_daily_appointments<'a>(
        storage: &'a HospitalStorage,
        date: &str,
    ) -> Vec<&'a Appointment> {
        storage
            .appointments
            .iter()
            .filter(|a| a.appointment_date == date)
            .collect()
    }

    // 14. Generate appointment summaries.
    // Uses map() to transform appointment records into strings.
    pub fn get_appointment_summaries(
        storage: &HospitalStorage,
    ) -> Vec<String> {
        storage
            .appointments
            .iter()
            .map(|a| {
                format!(
                    "Appointment ID: {} | Patient ID: {} | Doctor ID: {} | Date: {} | Time: {} | Status: {:?}",
                    a.appointment_id,
                    a.patient_id,
                    a.doctor_id,
                    a.appointment_date,
                    a.appointment_time,
                    a.status
                )
            })
            .collect()
    }

    // 15. Display all appointments
    pub fn display_all_appointments(storage: &HospitalStorage) {
        if storage.appointments.is_empty() {
            println!("No appointments found.");
            return;
        }

        println!("\n========== ALL APPOINTMENTS ==========");

        for appointment in &storage.appointments {
            appointment.display_info();
        }
    }

    // 16. Display daily appointment report
    pub fn display_daily_report(
        storage: &HospitalStorage,
        date: &str,
    ) {
        let appointments = Self::get_daily_appointments(storage, date);

        println!("\n========== DAILY APPOINTMENT REPORT ==========");
        println!("Date: {}", date);

        if appointments.is_empty() {
            println!("No appointments found for this date.");
            return;
        }

        for appointment in appointments {
            appointment.display_info();
        }
    }

    // 17. Display appointment statistics
    pub fn display_appointment_statistics(storage: &HospitalStorage) {
        let total = storage.appointments.len();
        let scheduled = Self::get_scheduled_appointments(storage).len();
        let completed = Self::count_completed_appointments(storage);
        let cancelled = Self::get_cancelled_appointments(storage).len();
        let revenue = Self::calculate_total_revenue(storage);

        println!("\n========== APPOINTMENT STATISTICS ==========");
        println!("Total Appointments     : {}", total);
        println!("Scheduled Appointments : {}", scheduled);
        println!("Completed Appointments : {}", completed);
        println!("Cancelled Appointments : {}", cancelled);
        println!("Total Revenue          : {:.2}", revenue);
        println!("============================================");
    }
}
