pub mod appointment_service;
pub mod doctor_service;
pub mod patient_service;

pub use appointment_service::AppointmentService;
pub use doctor_service::{DoctorService, DoctorUpdate};
pub use patient_service::{PatientService, PatientUpdate};

use crate::storage::IdCounter;

pub struct Hospital {
    pub patients: PatientService,
    pub doctors: DoctorService,
    pub appointments: AppointmentService,
    appointment_ids: IdCounter,
}

impl Hospital {
    pub fn new() -> Hospital {
        Hospital {
            patients: PatientService::new(),
            doctors: DoctorService::new(),
            appointments: AppointmentService::new(),
            appointment_ids: IdCounter::new(1),
        }
    }

    pub fn next_appointment_id(&self) -> u32 {
        loop {
            let candidate = self.appointment_ids.next_id();
            if self.appointments.find(candidate).is_none() {
                return candidate;
            }
        }
    }
}

impl Default for Hospital {
    fn default() -> Self {
        Hospital::new()
    }
}
