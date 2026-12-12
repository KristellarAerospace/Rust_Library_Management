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
    pub date: String,
    pub time: String,
    pub status: AppointmentStatus,
}