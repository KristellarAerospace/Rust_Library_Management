
use crate::errors::HospitalError;
use crate::models::{
    Appointment, AppointmentStatus, Doctor, Patient, PatientStatus,
};
use crate::traits::{Calculable, Validatable};

// Generic function to search records using their ID.
pub fn find_by_id<T, F>(
    items: &[T],
    id: u32,
    get_id: F,
) -> Option<&T>
where
    F: Fn(&T) -> u32,
{
    items.iter().find(|item| get_id(item) == id)
}

#[derive(Default)]
pub struct Hospital {
    pub patients: Vec<Patient>,
    pub doctors: Vec<Doctor>,
    pub appointments: Vec<Appointment>,
}

impl Hospital {
    // ---------------- PATIENT MANAGEMENT ----------------

    pub fn register_patient(
        &mut self,
        patient: Patient,
    ) -> Result<(), HospitalError> {
        patient
            .validate()
            .map_err(HospitalError::InvalidInput)?;

        if find_by_id(&self.patients, patient.patient_id, |p| p.patient_id)
            .is_some()
        {
            return Err(HospitalError::DuplicatePatientId);
        }

        self.patients.push(patient);
        Ok(())
    }

    pub fn search_patient(
        &self,
        patient_id: u32,
    ) -> Result<&Patient, HospitalError> {
        find_by_id(&self.patients, patient_id, |p| p.patient_id)
            .ok_or(HospitalError::PatientNotFound)
    }

    pub fn update_patient(
        &mut self,
        patient_id: u32,
        name: String,
        age: u8,
        phone: String,
    ) -> Result<(), HospitalError> {
        let patient = self
            .patients
            .iter_mut()
            .find(|p| p.patient_id == patient_id)
            .ok_or(HospitalError::PatientNotFound)?;

        let old_patient = patient.clone();

        patient.name = name;
        patient.age = age;
        patient.phone = phone;

        if let Err(error) = patient.validate() {
            *patient = old_patient;
            return Err(HospitalError::InvalidInput(error));
        }

        Ok(())
    }

    pub fn deactivate_patient(
        &mut self,
        patient_id: u32,
    ) -> Result<(), HospitalError> {
        let patient = self
            .patients
            .iter_mut()
            .find(|p| p.patient_id == patient_id)
            .ok_or(HospitalError::PatientNotFound)?;

        patient.status = PatientStatus::Inactive;
        Ok(())
    }

    pub fn active_patients(&self) -> Vec<&Patient> {
        self.patients
            .iter()
            .filter(|p| p.status == PatientStatus::Active)
            .collect()
    }

    pub fn inactive_patients(&self) -> Vec<&Patient> {
        self.patients
            .iter()
            .filter(|p| p.status == PatientStatus::Inactive)
            .collect()
    }

    // ---------------- DOCTOR MANAGEMENT ----------------

    pub fn add_doctor(
        &mut self,
        doctor: Doctor,
    ) -> Result<(), HospitalError> {
        doctor
            .validate()
            .map_err(HospitalError::InvalidInput)?;

        if find_by_id(&self.doctors, doctor.doctor_id, |d| d.doctor_id)
            .is_some()
        {
            return Err(HospitalError::DuplicateDoctorId);
        }

        self.doctors.push(doctor);
        Ok(())
    }

    pub fn search_doctor(
        &self,
        doctor_id: u32,
    ) -> Result<&Doctor, HospitalError> {
        find_by_id(&self.doctors, doctor_id, |d| d.doctor_id)
            .ok_or(HospitalError::DoctorNotFound)
    }

    pub fn doctors_by_specialization(
        &self,
        specialization: &str,
    ) -> Vec<&Doctor> {
        self.doctors
            .iter()
            .filter(|d| {
                d.specialization.eq_ignore_ascii_case(specialization)
            })
            .collect()
    }

    pub fn update_doctor(
        &mut self,
        doctor_id: u32,
        name: String,
        specialization: String,
        consultation_fee: f64,
    ) -> Result<(), HospitalError> {
        let doctor = self
            .doctors
            .iter_mut()
            .find(|d| d.doctor_id == doctor_id)
            .ok_or(HospitalError::DoctorNotFound)?;

        let old_name = doctor.name.clone();
        let old_specialization = doctor.specialization.clone();
        let old_fee = doctor.consultation_fee;

        doctor.name = name;
        doctor.specialization = specialization;
        doctor.consultation_fee = consultation_fee;

        if let Err(error) = doctor.validate() {
            doctor.name = old_name;
            doctor.specialization = old_specialization;
            doctor.consultation_fee = old_fee;
            return Err(HospitalError::InvalidInput(error));
        }

        Ok(())
    }

    pub fn change_doctor_availability(
        &mut self,
        doctor_id: u32,
        availability: bool,
    ) -> Result<(), HospitalError> {
        let doctor = self
            .doctors
            .iter_mut()
            .find(|d| d.doctor_id == doctor_id)
            .ok_or(HospitalError::DoctorNotFound)?;

        doctor.availability = availability;
        Ok(())
    }

    // ---------------- APPOINTMENT MANAGEMENT ----------------

    pub fn book_appointment(
        &mut self,
        appointment: Appointment,
    ) -> Result<(), HospitalError> {
        appointment
            .validate()
            .map_err(HospitalError::InvalidInput)?;

        if appointment.status != AppointmentStatus::Scheduled {
            return Err(HospitalError::InvalidAppointment);
        }

        if find_by_id(
            &self.appointments,
            appointment.appointment_id,
            |a| a.appointment_id,
        )
        .is_some()
        {
            return Err(HospitalError::DuplicateAppointmentId);
        }

        let patient = self.search_patient(appointment.patient_id)?;

        if patient.status != PatientStatus::Active {
            return Err(HospitalError::PatientInactive);
        }

        let doctor = self.search_doctor(appointment.doctor_id)?;

        if !doctor.availability {
            return Err(HospitalError::DoctorUnavailable);
        }

        let slot_taken = self.appointments.iter().any(|a| {
            a.doctor_id == appointment.doctor_id
                && a.appointment_date == appointment.appointment_date
                && a.appointment_time == appointment.appointment_time
                && a.status == AppointmentStatus::Scheduled
        });

        if slot_taken {
            return Err(HospitalError::SlotAlreadyBooked);
        }

        self.appointments.push(appointment);
        Ok(())
    }

    pub fn search_appointment(
        &self,
        appointment_id: u32,
    ) -> Result<&Appointment, HospitalError> {
        find_by_id(
            &self.appointments,
            appointment_id,
            |a| a.appointment_id,
        )
        .ok_or(HospitalError::AppointmentNotFound)
    }

    pub fn appointments_by_patient(
        &self,
        patient_id: u32,
    ) -> Vec<&Appointment> {
        self.appointments
            .iter()
            .filter(|a| a.patient_id == patient_id)
            .collect()
    }

    pub fn appointments_by_doctor(
        &self,
        doctor_id: u32,
    ) -> Vec<&Appointment> {
        self.appointments
            .iter()
            .filter(|a| a.doctor_id == doctor_id)
            .collect()
    }

    pub fn reschedule_appointment(
        &mut self,
        appointment_id: u32,
        new_date: String,
        new_time: String,
    ) -> Result<(), HospitalError> {
        if new_date.trim().is_empty() || new_time.trim().is_empty() {
            return Err(HospitalError::InvalidInput(
                "Date and time cannot be empty".to_string(),
            ));
        }

        let appointment = self
            .appointments
            .iter()
            .find(|a| a.appointment_id == appointment_id)
            .ok_or(HospitalError::AppointmentNotFound)?;

        if appointment.status != AppointmentStatus::Scheduled {
            return Err(HospitalError::InvalidAppointment);
        }

        let doctor_id = appointment.doctor_id;

        let slot_taken = self.appointments.iter().any(|a| {
            a.appointment_id != appointment_id
                && a.doctor_id == doctor_id
                && a.appointment_date == new_date
                && a.appointment_time == new_time
                && a.status == AppointmentStatus::Scheduled
        });

        if slot_taken {
            return Err(HospitalError::SlotAlreadyBooked);
        }

        let appointment = self
            .appointments
            .iter_mut()
            .find(|a| a.appointment_id == appointment_id)
            .ok_or(HospitalError::AppointmentNotFound)?;

        appointment.appointment_date = new_date;
        appointment.appointment_time = new_time;

        Ok(())
    }

    pub fn cancel_appointment(
        &mut self,
        appointment_id: u32,
    ) -> Result<(), HospitalError> {
        let appointment = self
            .appointments
            .iter_mut()
            .find(|a| a.appointment_id == appointment_id)
            .ok_or(HospitalError::AppointmentNotFound)?;

        if appointment.status != AppointmentStatus::Scheduled {
            return Err(HospitalError::InvalidAppointment);
        }

        appointment.status = AppointmentStatus::Cancelled;
        Ok(())
    }

    pub fn complete_appointment(
        &mut self,
        appointment_id: u32,
    ) -> Result<(), HospitalError> {
        let appointment = self
            .appointments
            .iter_mut()
            .find(|a| a.appointment_id == appointment_id)
            .ok_or(HospitalError::AppointmentNotFound)?;

        if appointment.status != AppointmentStatus::Scheduled {
            return Err(HospitalError::InvalidAppointment);
        }

        appointment.status = AppointmentStatus::Completed;
        Ok(())
    }

    pub fn appointment_history(&self) -> Vec<&Appointment> {
        self.appointments.iter().collect()
    }

    // ---------------- REPORTS AND ITERATORS ----------------

    pub fn completed_appointments(&self) -> Vec<&Appointment> {
        self.appointments
            .iter()
            .filter(|a| a.status == AppointmentStatus::Completed)
            .collect()
    }

    pub fn cancelled_appointments(&self) -> Vec<&Appointment> {
        self.appointments
            .iter()
            .filter(|a| a.status == AppointmentStatus::Cancelled)
            .collect()
    }

    pub fn completed_appointment_count(&self) -> usize {
        self.appointments
            .iter()
            .filter(|a| a.status == AppointmentStatus::Completed)
            .count()
    }

    pub fn total_consultation_revenue(&self) -> f64 {
        self.appointments
            .iter()
            .filter(|a| a.status == AppointmentStatus::Completed)
            .filter_map(|a| {
                self.doctors
                    .iter()
                    .find(|d| d.doctor_id == a.doctor_id)
            })
            .map(|doctor| doctor.calculate_fee())
            .fold(0.0, |total, fee| total + fee)
    }
}
