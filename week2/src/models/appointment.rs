
#[derive(Debug, Clone, PartialEq)]
pub enum AppointmentStatus {
    Scheduled,
    Cancelled,
    Completed,
}

#[derive(Debug, Clone)]
pub struct Appointment {
    pub appointment_id: u32,
    pub patient_id: u32,
    pub doctor_id: u32,
    pub appointment_date: String,
    pub appointment_time: String,
    pub status: AppointmentStatus,
}

impl Appointment {
    pub fn new(
        appointment_id: u32,
        patient_id: u32,
        doctor_id: u32,
        appointment_date: String,
        appointment_time: String,
    ) -> Self {
        Appointment {
            appointment_id,
            patient_id,
            doctor_id,
            appointment_date,
            appointment_time,
            status: AppointmentStatus::Scheduled,
        }
    }

    pub fn display(&self) {
        println!("--------------------------------");
        println!("Appointment ID : {}", self.appointment_id);
        println!("Patient ID     : {}", self.patient_id);
        println!("Doctor ID      : {}", self.doctor_id);
        println!("Date           : {}", self.appointment_date);
        println!("Time           : {}", self.appointment_time);
        println!("Status         : {:?}", self.status);
    }
}
