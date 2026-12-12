use crate::errors::{HospitalError, HospitalResult};
use crate::models::appointment::Appointment;
use crate::services::{DoctorService, PatientService};
use crate::traits::{find_by_id, find_by_id_mut, Validatable, DisplayInfo};
use crate::storage;

pub struct AppointmentService {
    appointments: Vec<Appointment>,
}

impl AppointmentService {
    pub fn new() -> Self {
        let appointments = storage::load_appointments().unwrap_or_default();
        Self { appointments }
    }

    pub fn book_appointment(
        &mut self,
        appointment_id: u32,
        patient_id: u32,
        doctor_id: u32,
        appointment_date: String,
        appointment_time: String,
        patient_service: &PatientService,
        doctor_service: &DoctorService,
    ) -> HospitalResult<&Appointment> {
        if find_by_id(&self.appointments, appointment_id, |a| a.appointment_id).is_some() {
            return Err(HospitalError::DuplicateAppointmentId);
        }

        let patient = patient_service.find_patient_by_id(patient_id).ok_or(HospitalError::PatientNotFound)?;
        if !patient.is_active() {
            return Err(HospitalError::PatientInactive);
        }

        let doctor = doctor_service.find_doctor_by_id(doctor_id).ok_or(HospitalError::DoctorNotFound)?;
        if !doctor.is_available() {
            return Err(HospitalError::DoctorUnavailable);
        }

        if self.is_slot_booked(doctor_id, &appointment_date, &appointment_time) {
            return Err(HospitalError::SlotAlreadyBooked);
        }

        let appointment = Appointment::new(appointment_id, patient_id, doctor_id, appointment_date, appointment_time);
        appointment.validate()?;
        self.appointments.push(appointment);
        storage::save_appointments(&self.appointments)?;
        Ok(self.appointments.last().unwrap())
    }

    fn is_slot_booked(&self, doctor_id: u32, date: &str, time: &str) -> bool {
        self.appointments.iter().any(|a| a.matches_slot(doctor_id, date, time))
    }

    pub fn get_all_appointments(&self) -> &[Appointment] {
        &self.appointments
    }

    pub fn find_appointment_by_id(&self, appointment_id: u32) -> Option<&Appointment> {
        find_by_id(&self.appointments, appointment_id, |a| a.appointment_id)
    }

    pub fn find_appointment_by_id_mut(&mut self, appointment_id: u32) -> Option<&mut Appointment> {
        find_by_id_mut(&mut self.appointments, appointment_id, |a| a.appointment_id)
    }

    pub fn search_by_patient_id(&self, patient_id: u32) -> Vec<&Appointment> {
        self.appointments.iter().filter(|a| a.patient_id == patient_id).collect()
    }

    pub fn search_by_doctor_id(&self, doctor_id: u32) -> Vec<&Appointment> {
        self.appointments.iter().filter(|a| a.doctor_id == doctor_id).collect()
    }

    pub fn reschedule_appointment(
        &mut self,
        appointment_id: u32,
        new_date: String,
        new_time: String,
        doctor_service: &DoctorService,
    ) -> HospitalResult<&Appointment> {
        // First get the appointment's doctor_id without holding a mutable reference
        let doctor_id = {
            let appointment = self.find_appointment_by_id(appointment_id).ok_or(HospitalError::AppointmentNotFound)?;
            appointment.doctor_id
        };
        
        let doctor = doctor_service.find_doctor_by_id(doctor_id).ok_or(HospitalError::DoctorNotFound)?;
        if !doctor.is_available() {
            return Err(HospitalError::DoctorUnavailable);
        }

        if self.is_slot_booked(doctor_id, &new_date, &new_time) {
            return Err(HospitalError::SlotAlreadyBooked);
        }

        // Now get mutable reference to reschedule
        let appointment = self.find_appointment_by_id_mut(appointment_id).ok_or(HospitalError::AppointmentNotFound)?;
        appointment.reschedule(new_date, new_time)?;
        let appointment_ref = appointment as *const Appointment;
        storage::save_appointments(&self.appointments)?;
        Ok(unsafe { &*appointment_ref })
    }

    pub fn cancel_appointment(&mut self, appointment_id: u32) -> HospitalResult<&Appointment> {
        let appointment = self.find_appointment_by_id_mut(appointment_id).ok_or(HospitalError::AppointmentNotFound)?;
        appointment.cancel()?;
        let appointment_ref = appointment as *const Appointment;
        storage::save_appointments(&self.appointments)?;
        Ok(unsafe { &*appointment_ref })
    }

    pub fn complete_appointment(&mut self, appointment_id: u32) -> HospitalResult<&Appointment> {
        let appointment = self.find_appointment_by_id_mut(appointment_id).ok_or(HospitalError::AppointmentNotFound)?;
        appointment.complete()?;
        let appointment_ref = appointment as *const Appointment;
        storage::save_appointments(&self.appointments)?;
        Ok(unsafe { &*appointment_ref })
    }

    pub fn get_appointment_history_for_patient(&self, patient_id: u32) -> Vec<&Appointment> {
        self.search_by_patient_id(patient_id)
    }

    pub fn get_appointment_history_for_doctor(&self, doctor_id: u32) -> Vec<&Appointment> {
        self.search_by_doctor_id(doctor_id)
    }

    pub fn get_completed_appointments(&self) -> Vec<&Appointment> {
        self.appointments.iter().filter(|a| a.is_completed()).collect()
    }

    pub fn get_cancelled_appointments(&self) -> Vec<&Appointment> {
        self.appointments.iter().filter(|a| a.is_cancelled()).collect()
    }

    pub fn get_scheduled_appointments(&self) -> Vec<&Appointment> {
        self.appointments.iter().filter(|a| a.is_scheduled()).collect()
    }

    pub fn count_completed_appointments(&self) -> usize {
        self.appointments.iter().filter(|a| a.is_completed()).count()
    }

    pub fn calculate_total_revenue(&self, doctor_service: &DoctorService) -> f64 {
        self.appointments
            .iter()
            .filter(|a| a.is_completed())
            .map(|a| {
                doctor_service
                    .find_doctor_by_id(a.doctor_id)
                    .map(|d| d.consultation_fee)
                    .unwrap_or(0.0)
            })
            .fold(0.0, |acc, fee| acc + fee)
    }

    pub fn daily_appointment_report(&self, date: &str) -> Vec<&Appointment> {
        self.appointments.iter().filter(|a| a.appointment_date == date).collect()
    }

    pub fn doctor_appointment_statistics(&self, doctor_service: &DoctorService) -> Vec<(String, usize, usize, usize)> {
        doctor_service.get_all_doctors().iter().map(|doctor| {
            let doctor_appointments = self.search_by_doctor_id(doctor.doctor_id);
            let scheduled = doctor_appointments.iter().filter(|a| a.is_scheduled()).count();
            let completed = doctor_appointments.iter().filter(|a| a.is_completed()).count();
            let cancelled = doctor_appointments.iter().filter(|a| a.is_cancelled()).count();
            (doctor.name.clone(), scheduled, completed, cancelled)
        }).collect()
    }

    pub fn display_all_appointments(&self) {
        if self.appointments.is_empty() {
            println!("No appointments scheduled.");
            return;
        }
        println!("\n--- All Appointments ---");
        for appointment in &self.appointments {
            appointment.display_info();
        }
    }

    pub fn display_appointments_by_patient(&self, patient_id: u32, patient_service: &PatientService) {
        let appointments = self.search_by_patient_id(patient_id);
        if appointments.is_empty() {
            println!("No appointments found for patient ID: {}", patient_id);
            return;
        }
        if let Some(patient) = patient_service.find_patient_by_id(patient_id) {
            println!("\n--- Appointments for Patient: {} (ID: {}) ---", patient.name, patient.patient_id);
        }
        for appointment in appointments {
            appointment.display_info();
        }
    }

    pub fn display_appointments_by_doctor(&self, doctor_id: u32, doctor_service: &DoctorService) {
        let appointments = self.search_by_doctor_id(doctor_id);
        if appointments.is_empty() {
            println!("No appointments found for doctor ID: {}", doctor_id);
            return;
        }
        if let Some(doctor) = doctor_service.find_doctor_by_id(doctor_id) {
            println!("\n--- Appointments for Doctor: {} (ID: {}) ---", doctor.name, doctor.doctor_id);
        }
        for appointment in appointments {
            appointment.display_info();
        }
    }

    pub fn display_completed_and_cancelled(&self) {
        let completed = self.get_completed_appointments();
        let cancelled = self.get_cancelled_appointments();

        println!("\n--- Completed Appointments ({}) ---", completed.len());
        for appointment in completed {
            appointment.display_info();
        }

        println!("\n--- Cancelled Appointments ({}) ---", cancelled.len());
        for appointment in cancelled {
            appointment.display_info();
        }
    }

    pub fn display_daily_report(&self, date: &str) {
        let appointments = self.daily_appointment_report(date);
        if appointments.is_empty() {
            println!("No appointments on {}", date);
            return;
        }
        println!("\n--- Daily Appointment Report for {} ---", date);
        for appointment in appointments {
            appointment.display_info();
        }
    }

    pub fn display_doctor_statistics(&self, doctor_service: &DoctorService) {
        let stats = self.doctor_appointment_statistics(doctor_service);
        println!("\n--- Doctor Appointment Statistics ---");
        for (name, scheduled, completed, cancelled) in stats {
            println!("Dr. {} | Scheduled: {} | Completed: {} | Cancelled: {}", name, scheduled, completed, cancelled);
        }
    }

    pub fn save(&self) -> HospitalResult<()> {
        storage::save_appointments(&self.appointments)
    }
}

impl Default for AppointmentService {
    fn default() -> Self {
        Self::new()
    }
}