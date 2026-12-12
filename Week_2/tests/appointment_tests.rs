
use week_2::errors::HospitalError;
use week_2::models::appointment::{Appointment, AppointmentStatus};
use week_2::models::doctor::Doctor;
use week_2::models::patient::{Gender, Patient, PatientStatus};
use week_2::services::appointment_service::AppointmentService;
use week_2::services::doctor_service::DoctorService;
use week_2::services::patient_service::PatientService;

fn sample_patient(id: u32) -> Patient {
    Patient {
        patient_id: id,
        name: "Rahul Sharma".to_string(),
        age: 25,
        phone: "9876543210".to_string(),
        gender: Gender::Male,
        status: PatientStatus::Active,
    }
}

fn sample_doctor(id: u32) -> Doctor {
    Doctor {
        doctor_id: id,
        name: "Dr. Amit Roy".to_string(),
        specialization: "Cardiology".to_string(),
        consultation_fee: 800.0,
        availability: true,
    }
}

fn sample_appointment(id: u32) -> Appointment {
    Appointment {
        appointment_id: id,
        patient_id: 101,
        doctor_id: 201,
        date: "2026-12-15".to_string(),
        time: "10:00 AM".to_string(),
        status: AppointmentStatus::Scheduled,
    }
}

fn setup() -> (PatientService, DoctorService, AppointmentService) {
    let mut patients = PatientService::new();
    let mut doctors = DoctorService::new();
    let appointments = AppointmentService::new();

    patients.add_patient(sample_patient(101)).unwrap();
    doctors.add_doctor(sample_doctor(201)).unwrap();

    (patients, doctors, appointments)
}

#[test]
fn test_book_appointment() {
    let (patients, doctors, mut appointments) = setup();

    assert_eq!(
        appointments.book_appointment(
            sample_appointment(301),
            patients.all_patients(),
            doctors.all_doctors()
        ),
        Ok(())
    );

    assert_eq!(appointments.all_appointments().len(), 1);
}

#[test]
fn test_double_booking() {
    let (patients, doctors, mut appointments) = setup();

    appointments.book_appointment(
        sample_appointment(301),
        patients.all_patients(),
        doctors.all_doctors()
    ).unwrap();

    let mut second = sample_appointment(302);
    second.patient_id = 102;

    // Add the second patient.
    // This requires rebuilding the patient service with both records.
    let mut patients = PatientService::new();
    patients.add_patient(sample_patient(101)).unwrap();

    let mut second_patient = sample_patient(102);
    second_patient.name = "Priya Sharma".to_string();
    patients.add_patient(second_patient).unwrap();

    assert_eq!(
        appointments.book_appointment(
            second,
            patients.all_patients(),
            doctors.all_doctors()
        ),
        Err(HospitalError::SlotAlreadyBooked)
    );
}

#[test]
fn test_cancel_appointment() {
    let (patients, doctors, mut appointments) = setup();

    appointments.book_appointment(
        sample_appointment(301),
        patients.all_patients(),
        doctors.all_doctors()
    ).unwrap();

    assert_eq!(appointments.cancel_appointment(301), Ok(()));

    assert_eq!(
        appointments.find_appointment_by_id(301).unwrap().status,
        AppointmentStatus::Cancelled
    );
}

#[test]
fn test_complete_appointment() {
    let (patients, doctors, mut appointments) = setup();

    appointments.book_appointment(
        sample_appointment(301),
        patients.all_patients(),
        doctors.all_doctors()
    ).unwrap();

    assert_eq!(appointments.complete_appointment(301), Ok(()));

    assert_eq!(
        appointments.find_appointment_by_id(301).unwrap().status,
        AppointmentStatus::Completed
    );
}

#[test]
fn test_cannot_cancel_completed_appointment() {
    let (patients, doctors, mut appointments) = setup();

    appointments.book_appointment(
        sample_appointment(301),
        patients.all_patients(),
        doctors.all_doctors()
    ).unwrap();

    appointments.complete_appointment(301).unwrap();

    assert_eq!(
        appointments.cancel_appointment(301),
        Err(HospitalError::AppointmentAlreadyCompleted)
    );
}

#[test]
fn test_cannot_complete_cancelled_appointment() {
    let (patients, doctors, mut appointments) = setup();

    appointments.book_appointment(
        sample_appointment(301),
        patients.all_patients(),
        doctors.all_doctors()
    ).unwrap();

    appointments.cancel_appointment(301).unwrap();

    assert_eq!(
        appointments.complete_appointment(301),
        Err(HospitalError::InvalidAppointmentStatus)
    );

}


fn make_extra_appointment(
    appointment_id: u32,
    patient_id: u32,
    doctor_id: u32,
    date: &str,
    time: &str,
) -> week_2::models::appointment::Appointment {
    use week_2::models::appointment::AppointmentStatus;

    week_2::models::appointment::Appointment {
        appointment_id,
        patient_id,
        doctor_id,
        date: date.to_string(),
        time: time.to_string(),
        status: AppointmentStatus::Scheduled,
    }
}

#[test]
fn test_booking_with_inactive_patient() {
    use week_2::models::doctor::Doctor;
    use week_2::models::patient::{Gender, Patient, PatientStatus};
    use week_2::services::appointment_service::AppointmentService;
    use week_2::errors::HospitalError;

    let mut service = AppointmentService::new();

    let patient = Patient {
        patient_id: 601,
        name: "Inactive Patient".to_string(),
        age: 35,
        phone: "9876543210".to_string(),
        gender: Gender::Other,
        status: PatientStatus::Inactive,
    };

    let doctor = Doctor {
        doctor_id: 701,
        name: "Dr. Test".to_string(),
        specialization: "Cardiology".to_string(),
        consultation_fee: 800.0,
        availability: true,
    };

    let appointment =
        make_extra_appointment(801, 601, 701, "2026-12-20", "10:00 AM");

    let result =
        service.book_appointment(appointment, &[patient], &[doctor]);

    assert!(matches!(result, Err(HospitalError::PatientInactive)));
}

#[test]
fn test_booking_with_unavailable_doctor() {
    use week_2::models::doctor::Doctor;
    use week_2::models::patient::{Gender, Patient, PatientStatus};
    use week_2::services::appointment_service::AppointmentService;
    use week_2::errors::HospitalError;

    let mut service = AppointmentService::new();

    let patient = Patient {
        patient_id: 602,
        name: "Active Patient".to_string(),
        age: 30,
        phone: "9876543211".to_string(),
        gender: Gender::Female,
        status: PatientStatus::Active,
    };

    let doctor = Doctor {
        doctor_id: 702,
        name: "Dr. Unavailable".to_string(),
        specialization: "Neurology".to_string(),
        consultation_fee: 1000.0,
        availability: false,
    };

    let appointment =
        make_extra_appointment(802, 602, 702, "2026-12-20", "11:00 AM");

    let result =
        service.book_appointment(appointment, &[patient], &[doctor]);

    assert!(matches!(result, Err(HospitalError::DoctorUnavailable)));
}

#[test]
fn test_reschedule_appointment_success() {
    use week_2::models::doctor::Doctor;
    use week_2::models::patient::{Gender, Patient, PatientStatus};
    use week_2::services::appointment_service::AppointmentService;

    let mut service = AppointmentService::new();

    let patient = Patient {
        patient_id: 603,
        name: "Reschedule Patient".to_string(),
        age: 26,
        phone: "9876543212".to_string(),
        gender: Gender::Female,
        status: PatientStatus::Active,
    };

    let doctor = Doctor {
        doctor_id: 703,
        name: "Dr. Available".to_string(),
        specialization: "Cardiology".to_string(),
        consultation_fee: 900.0,
        availability: true,
    };

    let appointment =
        make_extra_appointment(803, 603, 703, "2026-12-20", "10:00 AM");

    service
        .book_appointment(appointment, &[patient], &[doctor.clone()])
        .unwrap();

    service
        .reschedule_appointment(
            803,
            "2026-12-21".to_string(),
            "11:00 AM".to_string(),
            &[doctor],
        )
        .unwrap();

    let updated = service.find_appointment_by_id(803).unwrap();

    assert_eq!(updated.date, "2026-12-21");
    assert_eq!(updated.time, "11:00 AM");
}

#[test]
fn test_booking_released_slot_after_cancellation() {
    use week_2::models::doctor::Doctor;
    use week_2::models::patient::{Gender, Patient, PatientStatus};
    use week_2::services::appointment_service::AppointmentService;

    let mut service = AppointmentService::new();

    let patient1 = Patient {
        patient_id: 604,
        name: "First Patient".to_string(),
        age: 25,
        phone: "9876543213".to_string(),
        gender: Gender::Male,
        status: PatientStatus::Active,
    };

    let patient2 = Patient {
        patient_id: 605,
        name: "Second Patient".to_string(),
        age: 29,
        phone: "9876543214".to_string(),
        gender: Gender::Female,
        status: PatientStatus::Active,
    };

    let doctor = Doctor {
        doctor_id: 704,
        name: "Dr. Slot Test".to_string(),
        specialization: "General Medicine".to_string(),
        consultation_fee: 500.0,
        availability: true,
    };

    let patients = vec![patient1, patient2];
    let doctors = vec![doctor];

    let first =
        make_extra_appointment(804, 604, 704, "2026-12-22", "10:00 AM");

    service
        .book_appointment(first, &patients, &doctors)
        .unwrap();

    service.cancel_appointment(804).unwrap();

    let second =
        make_extra_appointment(805, 605, 704, "2026-12-22", "10:00 AM");

    let result = service.book_appointment(second, &patients, &doctors);

    assert!(result.is_ok());
}


