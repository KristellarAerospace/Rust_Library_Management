
use week_2::generics::find_by_id;
use week_2::models::appointment::{Appointment, AppointmentStatus};
use week_2::models::doctor::Doctor;
use week_2::models::patient::{Gender, Patient, PatientStatus};
use week_2::services::appointment_service::AppointmentService;
use week_2::services::doctor_service::DoctorService;
use week_2::services::patient_service::PatientService;
use week_2::traits::{Calculable, DisplayInfo};

fn create_appointment(
    appointment_id: u32,
    patient_id: u32,
    doctor_id: u32,
    date: &str,
    time: &str,
) -> Appointment {
    Appointment {
        appointment_id,
        patient_id,
        doctor_id,
        date: date.to_string(),
        time: time.to_string(),
        status: AppointmentStatus::Scheduled,
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut patient_service = PatientService::new();
    let mut doctor_service = DoctorService::new();
    let mut appointment_service = AppointmentService::new();

    //Register patients
    
    println!("\nPATIENT REGISTRATION");

    let patient1 = Patient {
        patient_id: 101,
        name: "Rahul Sharma".to_string(),
        age: 25,
        phone: "9876543210".to_string(),
        gender: Gender::Male,
        status: PatientStatus::Active,
    };

    let patient2 = Patient {
        patient_id: 102,
        name: "Priya Das".to_string(),
        age: 30,
        phone: "9876543211".to_string(),
        gender: Gender::Female,
        status: PatientStatus::Active,
    };

    patient_service.add_patient(patient1)?;
    patient_service.add_patient(patient2)?;

    patient_service.display_patients();

    //Add doctors

    println!("\nDOCTOR REGISTRATION");

    let doctor1 = Doctor {
        doctor_id: 201,
        name: "Dr. Amit Roy".to_string(),
        specialization: "Cardiology".to_string(),
        consultation_fee: 800.0,
        availability: true,
    };

    let doctor2 = Doctor {
        doctor_id: 202,
        name: "Dr. Neha Sen".to_string(),
        specialization: "Neurology".to_string(),
        consultation_fee: 1200.0,
        availability: true,
    };

    doctor_service.add_doctor(doctor1)?;
    doctor_service.add_doctor(doctor2)?;

    doctor_service.display_doctors();

    // Demonstrate DisplayInfo trait
    println!("\nDISPLAY INFO TRAIT");

    if let Some(patient) = patient_service.find_patient_by_id(101) {
        patient.display_info();
    }

    if let Some(doctor) = doctor_service.find_doctor_by_id(201) {
        doctor.display_info();
    }

    // Demonstrate generic search
     println!("\nGENERIC SEARCH");

    if let Some(patient) = find_by_id(
        patient_service.all_patients(),
        102,
        |p| p.patient_id,
    ) {
        println!("Generic search found patient: {}", patient.name);
    }

    if let Some(doctor) = find_by_id(
        doctor_service.all_doctors(),
        202,
        |d| d.doctor_id,
    ) {
        println!("Generic search found doctor: {}", doctor.name);
    }

    println!("\nITERATOR MAP");

    let patient_names: Vec<String> = patient_service
        .all_patients()
        .iter()
        .map(|patient| patient.name.clone())
        .collect();

    println!("Registered patient names: {:?}", patient_names);

    // Demonstrate Calculable trait
    println!("\nCALCULABLE TRAIT");

    if let Some(doctor) = doctor_service.find_doctor_by_id(201) {
        println!("Doctor: {}", doctor.name);
        println!("Consultation fee: {:.2}", doctor.calculate_fee());
    }
    // Book an appointment
    println!("\nBOOK APPOINTMENT");

    let appointment1 =
        create_appointment(301, 101, 201, "2026-12-15", "10:00 AM");

    match appointment_service.book_appointment(
        appointment1,
        patient_service.all_patients(),
        doctor_service.all_doctors(),
    ) {
        Ok(()) => println!("Appointment 301 booked successfully."),
        Err(error) => println!("Booking failed: {}", error),
    }

    // Cancel the appointment
    println!("\nCANCEL APPOINTMENT");

    match appointment_service.cancel_appointment(301) {
        Ok(()) => println!("Appointment 301 cancelled successfully."),
        Err(error) => println!("Cancellation failed: {}", error),
    }

    // Reuse the released time slot
    println!("\nREUSE CANCELLED SLOT");

    let appointment2 =
        create_appointment(302, 102, 201, "2026-12-15", "10:00 AM");

    match appointment_service.book_appointment(
        appointment2,
        patient_service.all_patients(),
        doctor_service.all_doctors(),
    ) {
        Ok(()) => println!("Appointment 302 booked in the released slot."),
        Err(error) => println!("Booking failed: {}", error),
    }

    // Demonstrate double-booking prevention
    println!("\nDOUBLE BOOKING VALIDATION");

    let appointment3 =
        create_appointment(303, 101, 201, "2026-12-15", "10:00 AM");

    match appointment_service.book_appointment(
        appointment3,
        patient_service.all_patients(),
        doctor_service.all_doctors(),
    ) {
        Ok(()) => println!("Appointment 303 booked."),
        Err(error) => println!("Expected booking rejection: {}", error),
    }

    // Complete an appointment
    println!("\nCOMPLETE APPOINTMENT");

    match appointment_service.complete_appointment(302) {
        Ok(()) => println!("Appointment 302 completed successfully."),
        Err(error) => println!("Completion failed: {}", error),
    }

    // A completed appointment cannot be cancelled.
    println!("\nINVALID STATUS TRANSITION");

    match appointment_service.cancel_appointment(302) {
        Ok(()) => println!("Appointment cancelled."),
        Err(error) => println!("Expected rejection: {}", error),
    }

    // Appointment reports
    println!("\nCOMPLETED APPOINTMENTS");

    for appointment in appointment_service.completed_appointments() {
        println!("{:?}", appointment);
    }

    println!(
        "Total completed appointments: {}",
        appointment_service.completed_appointment_count()
    );

    println!("\nCANCELLED APPOINTMENTS");

    for appointment in appointment_service.cancelled_appointments() {
        println!("{:?}", appointment);
    }

    // Daily appointment report
    println!("\nDAILY APPOINTMENT REPORT");

    let report_date = "2026-12-15";

    for appointment in appointment_service.daily_appointment_report(report_date) {
        println!("{:?}", appointment);
    }

    // Calculate completed consultation revenue
    println!("\nCONSULTATION REVENUE");

    let revenue = appointment_service
        .calculate_completed_revenue(doctor_service.all_doctors())?;

    println!("Total completed consultation revenue: {:.2}", revenue);

    // Patient appointment history
    println!("\nPATIENT APPOINTMENT HISTORY");

    for appointment in appointment_service.appointment_history(102) {
        println!("{:?}", appointment);
    }

    // Display all appointments
    println!("\nALL APPOINTMENTS");

    appointment_service.display_appointments();

    Ok(())
}
