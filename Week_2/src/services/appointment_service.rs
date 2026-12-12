
use crate::errors::HospitalError;
use crate::models::appointment::{Appointment, AppointmentStatus};
use crate::models::doctor::Doctor;
use crate::models::patient::{Patient, PatientStatus};
use crate::traits::Validatable;

pub struct AppointmentService {
    appointments: Vec<Appointment>,
}

impl AppointmentService {
    pub fn new() -> Self {
        AppointmentService {
            appointments: Vec::new(),
        }
    }

    pub fn book_appointment(
        &mut self,
        appointment: Appointment,
        patients: &[Patient],
        doctors: &[Doctor],
    ) -> Result<(), HospitalError> {

        if self.appointments.iter().any(|a|
            a.appointment_id == appointment.appointment_id
        ) {
            return Err(HospitalError::DuplicateAppointmentId);
        }

        // ? returns the error immediately if the patient does not exist.
        let patient = patients.iter()
            .find(|p| p.patient_id == appointment.patient_id)
            .ok_or(HospitalError::PatientNotFound)?;

        if patient.status != PatientStatus::Active {
            return Err(HospitalError::PatientInactive);
        }

        // Check that the doctor exists.
        let doctor = doctors.iter()
            .find(|d| d.doctor_id == appointment.doctor_id)
            .ok_or(HospitalError::DoctorNotFound)?;

        if !doctor.availability {
            return Err(HospitalError::DoctorUnavailable);
        }

        if appointment.status != AppointmentStatus::Scheduled {
            return Err(HospitalError::InvalidAppointmentStatus);
        }

        // Prevent double booking.
        let slot_taken = self.appointments.iter().any(|a| {
            a.doctor_id == appointment.doctor_id
                && a.date == appointment.date
                && a.time == appointment.time
                && a.status != AppointmentStatus::Cancelled
        });

        appointment.validate()
            .map_err(|_| HospitalError::InvalidAppointment)?;

        if slot_taken {
            return Err(HospitalError::SlotAlreadyBooked);
        }

        self.appointments.push(appointment);
        Ok(())
    }

    pub fn display_appointments(&self) {
        if self.appointments.is_empty() {
            println!("No appointments found.");
            return;
        }

        for appointment in &self.appointments {
            println!("{:?}", appointment);
        }
    }

    pub fn find_appointment_by_id(
        &self,
        id: u32,
    ) -> Option<&Appointment> {
        self.appointments.iter().find(|a|
            a.appointment_id == id
        )
    }

    pub fn find_by_patient(
        &self,
        patient_id: u32,
    ) -> Vec<&Appointment> {
        self.appointments.iter()
            .filter(|a| a.patient_id == patient_id)
            .collect()
    }

    pub fn find_by_doctor(
        &self,
        doctor_id: u32,
    ) -> Vec<&Appointment> {
        self.appointments.iter()
            .filter(|a| a.doctor_id == doctor_id)
            .collect()
    }

    pub fn reschedule_appointment(
        &mut self,
        appointment_id: u32,
        new_date: String,
        new_time: String,
        doctors: &[Doctor],
    ) -> Result<(), HospitalError> {

        let index = self.appointments.iter()
            .position(|a| a.appointment_id == appointment_id)
            .ok_or(HospitalError::AppointmentNotFound)?;

        if self.appointments[index].status != AppointmentStatus::Scheduled {
            return Err(HospitalError::InvalidAppointmentStatus);
        }

        let doctor_id = self.appointments[index].doctor_id;

        let doctor = doctors.iter()
            .find(|d| d.doctor_id == doctor_id)
            .ok_or(HospitalError::DoctorNotFound)?;

        if !doctor.availability {
            return Err(HospitalError::DoctorUnavailable);
        }

        let slot_taken = self.appointments.iter()
            .enumerate()
            .any(|(i, a)| {
                i != index
                    && a.doctor_id == doctor_id
                    && a.date == new_date
                    && a.time == new_time
                    && a.status != AppointmentStatus::Cancelled
            });

        if slot_taken {
            return Err(HospitalError::SlotAlreadyBooked);
        }

        self.appointments[index].date = new_date;
        self.appointments[index].time = new_time;

        Ok(())
    }

    pub fn cancel_appointment(
        &mut self,
        id: u32,
    ) -> Result<(), HospitalError> {
        let appointment = self.appointments.iter_mut()
            .find(|a| a.appointment_id == id)
            .ok_or(HospitalError::AppointmentNotFound)?;

        match appointment.status {
            AppointmentStatus::Scheduled => {
                appointment.status = AppointmentStatus::Cancelled;
                Ok(())
            }
            AppointmentStatus::Completed => {
                Err(HospitalError::AppointmentAlreadyCompleted)
            }
            AppointmentStatus::Cancelled => {
                Err(HospitalError::AppointmentAlreadyCancelled)
            }
        }
    }

    pub fn complete_appointment(
        &mut self,
        id: u32,
    ) -> Result<(), HospitalError> {
        let appointment = self.appointments.iter_mut()
            .find(|a| a.appointment_id == id)
            .ok_or(HospitalError::AppointmentNotFound)?;

        match appointment.status {
            AppointmentStatus::Scheduled => {
                appointment.status = AppointmentStatus::Completed;
                Ok(())
            }
            AppointmentStatus::Cancelled => {
                Err(HospitalError::InvalidAppointmentStatus)
            }
            AppointmentStatus::Completed => {
                Err(HospitalError::AppointmentAlreadyCompleted)
            }
        }
    }

    pub fn appointment_history(
        &self,
        patient_id: u32,
    ) -> Vec<&Appointment> {
        self.appointments.iter()
            .filter(|a| a.patient_id == patient_id)
            .collect()
    }

    pub fn all_appointments(&self) -> &[Appointment] {
        &self.appointments
    }


    // List all completed appointments.
    pub fn completed_appointments(&self) -> Vec<&Appointment> {
        self.appointments
            .iter()
            .filter(|a| a.status == AppointmentStatus::Completed)
            .collect()
    }

    // List all cancelled appointments.
    pub fn cancelled_appointments(&self) -> Vec<&Appointment> {
        self.appointments
            .iter()
            .filter(|a| a.status == AppointmentStatus::Cancelled)
            .collect()
    }

    // Count completed appointments.
    pub fn completed_appointment_count(&self) -> usize {
        self.appointments
            .iter()
            .filter(|a| a.status == AppointmentStatus::Completed)
            .count()
    }

    // Generate a report for a particular date.
    pub fn daily_appointment_report(
        &self,
        date: &str,
    ) -> Vec<&Appointment> {
        self.appointments
            .iter()
            .filter(|a| a.date == date)
            .collect()
    }

    // Calculate revenue from completed appointments.
    pub fn calculate_completed_revenue(
        &self,
        doctors: &[Doctor],
    ) -> Result<f64, HospitalError> {
        self.appointments
            .iter()
            .filter(|a| a.status == AppointmentStatus::Completed)
            .fold(Ok(0.0), |total, appointment| {
                let total = total?;

                let doctor = doctors
                    .iter()
                    .find(|d| d.doctor_id == appointment.doctor_id)
                    .ok_or(HospitalError::DoctorNotFound)?;

                Ok(total + doctor.consultation_fee)
            })
    }

}
