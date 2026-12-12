use hospital_management::*;

fn patient(id:u32, status:PatientStatus)->Patient {
    Patient { patient_id:id, name:format!("Patient{id}"), age:30, phone:"9999999999".into(), gender:Gender::Other, status }
}
fn doctor(id:u32, available:bool)->Doctor {
    Doctor { doctor_id:id, name:format!("Doctor{id}"), specialization:"Cardiology".into(), consultation_fee:500.0, availability:available }
}
fn appointment(id:u32, patient_id:u32, doctor_id:u32, time:&str)->Appointment {
    Appointment { appointment_id:id, patient_id, doctor_id, appointment_date:"2026-12-20".into(), appointment_time:time.into(), status:AppointmentStatus::Scheduled }
}

#[test] fn register_valid_patient() { let mut h=Hospital::default(); assert!(h.register_patient(patient(1,PatientStatus::Active)).is_ok()); }
#[test] fn duplicate_patient_id_rejected() { let mut h=Hospital::default(); h.register_patient(patient(1,PatientStatus::Active)).unwrap(); assert_eq!(h.register_patient(patient(1,PatientStatus::Active)),Err(HospitalError::DuplicatePatientId)); }
#[test] fn search_existing_patient() { let h=Hospital { patients:vec![patient(1,PatientStatus::Active)], ..Default::default() }; assert!(find_by_id(&h.patients,1,|p|p.patient_id).is_some()); }
#[test] fn search_missing_patient_returns_none() { let h=Hospital::default(); assert!(find_by_id(&h.patients,99,|p|p.patient_id).is_none()); }
#[test] fn add_valid_doctor() { let mut h=Hospital::default(); assert!(h.add_doctor(doctor(1,true)).is_ok()); }
#[test] fn book_valid_appointment() { let mut h=Hospital::default(); h.register_patient(patient(1,PatientStatus::Active)).unwrap(); h.add_doctor(doctor(1,true)).unwrap(); assert!(h.book_appointment(appointment(1,1,1,"10:00")).is_ok()); }
#[test] fn inactive_patient_cannot_book() { let mut h=Hospital::default(); h.register_patient(patient(1,PatientStatus::Inactive)).unwrap(); h.add_doctor(doctor(1,true)).unwrap(); assert_eq!(h.book_appointment(appointment(1,1,1,"10:00")),Err(HospitalError::PatientInactive)); }
#[test] fn unavailable_doctor_cannot_be_booked() { let mut h=Hospital::default(); h.register_patient(patient(1,PatientStatus::Active)).unwrap(); h.add_doctor(doctor(1,false)).unwrap(); assert_eq!(h.book_appointment(appointment(1,1,1,"10:00")),Err(HospitalError::DoctorUnavailable)); }
#[test] fn occupied_slot_rejected() { let mut h=Hospital::default(); h.register_patient(patient(1,PatientStatus::Active)).unwrap(); h.register_patient(patient(2,PatientStatus::Active)).unwrap(); h.add_doctor(doctor(1,true)).unwrap(); h.book_appointment(appointment(1,1,1,"10:00")).unwrap(); assert_eq!(h.book_appointment(appointment(2,2,1,"10:00")),Err(HospitalError::SlotAlreadyBooked)); }
#[test] fn reschedule_to_free_slot() { let mut h=Hospital::default(); h.register_patient(patient(1,PatientStatus::Active)).unwrap(); h.add_doctor(doctor(1,true)).unwrap(); h.book_appointment(appointment(1,1,1,"10:00")).unwrap(); assert!(h.reschedule_appointment(1,"2026-12-21".into(),"11:00".into()).is_ok()); }
#[test] fn cancel_scheduled_appointment() { let mut h=Hospital::default(); h.register_patient(patient(1,PatientStatus::Active)).unwrap(); h.add_doctor(doctor(1,true)).unwrap(); h.book_appointment(appointment(1,1,1,"10:00")).unwrap(); assert!(h.cancel_appointment(1).is_ok()); assert_eq!(h.appointments[0].status,AppointmentStatus::Cancelled); }
#[test] fn cancelled_appointment_cannot_be_completed() { let mut h=Hospital::default(); h.register_patient(patient(1,PatientStatus::Active)).unwrap(); h.add_doctor(doctor(1,true)).unwrap(); h.book_appointment(appointment(1,1,1,"10:00")).unwrap(); h.cancel_appointment(1).unwrap(); assert_eq!(h.complete_appointment(1),Err(HospitalError::InvalidAppointment)); }
#[test] fn cancelled_slot_can_be_rebooked() { let mut h=Hospital::default(); h.register_patient(patient(1,PatientStatus::Active)).unwrap(); h.register_patient(patient(2,PatientStatus::Active)).unwrap(); h.add_doctor(doctor(1,true)).unwrap(); h.book_appointment(appointment(1,1,1,"10:00")).unwrap(); h.cancel_appointment(1).unwrap(); assert!(h.book_appointment(appointment(2,2,1,"10:00")).is_ok()); }
#[test] fn completed_appointment_cannot_be_cancelled() { let mut h=Hospital::default(); h.register_patient(patient(1,PatientStatus::Active)).unwrap(); h.add_doctor(doctor(1,true)).unwrap(); h.book_appointment(appointment(1,1,1,"10:00")).unwrap(); h.complete_appointment(1).unwrap(); assert_eq!(h.cancel_appointment(1),Err(HospitalError::InvalidAppointment)); }
#[test] fn completed_revenue_is_calculated() { let mut h=Hospital::default(); h.register_patient(patient(1,PatientStatus::Active)).unwrap(); h.add_doctor(doctor(1,true)).unwrap(); h.book_appointment(appointment(1,1,1,"10:00")).unwrap(); h.complete_appointment(1).unwrap(); assert_eq!(h.completed_revenue(),500.0); }
