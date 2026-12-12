mod models;
mod services;
mod traits;
mod errors;
mod storage;

use models::{Gender};
use services::{PatientService, DoctorService, AppointmentService};
use traits::DisplayInfo;
use std::io::{self, Write};

fn main() {
    println!("========================================");
    println!("  Hospital Appointment & Patient Management System");
    println!("========================================\n");

    let mut patient_service = PatientService::new();
    let mut doctor_service = DoctorService::new();
    let mut appointment_service = AppointmentService::new();

    loop {
        print_main_menu();
        let choice = read_input("Enter your choice: ");
        
        match choice.trim() {
            "1" => patient_menu(&mut patient_service),
            "2" => doctor_menu(&mut doctor_service),
            "3" => appointment_menu(&mut appointment_service, &patient_service, &doctor_service),
            "4" => report_menu(&appointment_service, &doctor_service),
            "5" => {
                println!("Saving data and exiting...");
                let _ = patient_service.save();
                let _ = doctor_service.save();
                let _ = appointment_service.save();
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid choice. Please try again."),
        }
    }
}

fn print_main_menu() {
    println!("\n========== MAIN MENU ==========");
    println!("1. Patient Management");
    println!("2. Doctor Management");
    println!("3. Appointment Management");
    println!("4. Reports");
    println!("5. Exit");
    println!("================================");
}

fn patient_menu(service: &mut PatientService) {
    loop {
        println!("\n------ PATIENT MANAGEMENT ------");
        println!("1. Register Patient");
        println!("2. Display All Patients");
        println!("3. Search Patient by ID");
        println!("4. Search Patient by Name");
        println!("5. Update Patient");
        println!("6. Deactivate Patient");
        println!("7. Activate Patient");
        println!("8. Display Active Patients");
        println!("9. Display Inactive Patients");
        println!("10. Back to Main Menu");
        println!("--------------------------------");

        let choice = read_input("Enter your choice: ");
        
        match choice.trim() {
            "1" => register_patient(service),
            "2" => service.display_all_patients(),
            "3" => search_patient_by_id(service),
            "4" => search_patient_by_name(service),
            "5" => update_patient(service),
            "6" => deactivate_patient(service),
            "7" => activate_patient(service),
            "8" => service.display_active_patients(),
            "9" => service.display_inactive_patients(),
            "10" => break,
            _ => println!("Invalid choice."),
        }
    }
}

fn register_patient(service: &mut PatientService) {
    println!("\n--- Register New Patient ---");
    let patient_id = read_input("Patient ID: ").parse::<u32>().unwrap_or(0);
    let name = read_input("Name: ");
    let age = read_input("Age: ").parse::<u8>().unwrap_or(0);
    let phone = read_input("Phone: ");
    let gender = read_gender();

    match service.register_patient(patient_id, name, age, phone, gender) {
        Ok(patient) => {
            println!("Patient registered successfully!");
            patient.display_info();
        }
        Err(e) => println!("Error: {}", e),
    }
}

fn read_gender() -> Gender {
    loop {
        println!("Gender (1=Male, 2=Female, 3=Other): ");
        let choice = read_input("Choice: ");
        match choice.trim() {
            "1" => return Gender::Male,
            "2" => return Gender::Female,
            "3" => return Gender::Other,
            _ => println!("Invalid choice. Please enter 1, 2, or 3."),
        }
    }
}

fn search_patient_by_id(service: &PatientService) {
    let id = read_input("Enter Patient ID: ").parse::<u32>().unwrap_or(0);
    match service.find_patient_by_id(id) {
        Some(patient) => patient.display_info(),
        None => println!("Patient not found."),
    }
}

fn search_patient_by_name(service: &PatientService) {
    let name = read_input("Enter name to search: ");
    let results = service.search_patients_by_name(&name);
    if results.is_empty() {
        println!("No patients found with name containing '{}'.", name);
    } else {
        println!("\n--- Search Results ---");
        for patient in results {
            patient.display_info();
        }
    }
}

fn update_patient(service: &mut PatientService) {
    let id = read_input("Enter Patient ID: ").parse::<u32>().unwrap_or(0);
    if service.find_patient_by_id(id).is_none() {
        println!("Patient not found.");
        return;
    }
    
    println!("Leave blank to keep current value.");
    let name = read_optional("Name: ");
    let age = read_optional("Age: ").and_then(|s| s.parse::<u8>().ok());
    let phone = read_optional("Phone: ");
    let gender = read_optional_gender();

    match service.update_patient(id, name, age, phone, gender) {
        Ok(patient) => {
            println!("Patient updated successfully!");
            patient.display_info();
        }
        Err(e) => println!("Error: {}", e),
    }
}

fn read_optional(prompt: &str) -> Option<String> {
    let input = read_input(prompt);
    if input.trim().is_empty() { None } else { Some(input) }
}

fn read_optional_gender() -> Option<Gender> {
    let input = read_input("Gender (1=Male, 2=Female, 3=Other, Enter=skip): ");
    match input.trim() {
        "1" => Some(Gender::Male),
        "2" => Some(Gender::Female),
        "3" => Some(Gender::Other),
        "" => None,
        _ => {
            println!("Invalid input, skipping gender update.");
            None
        }
    }
}

fn deactivate_patient(service: &mut PatientService) {
    let id = read_input("Enter Patient ID: ").parse::<u32>().unwrap_or(0);
    match service.deactivate_patient(id) {
        Ok(patient) => {
            println!("Patient deactivated successfully!");
            patient.display_info();
        }
        Err(e) => println!("Error: {}", e),
    }
}

fn activate_patient(service: &mut PatientService) {
    let id = read_input("Enter Patient ID: ").parse::<u32>().unwrap_or(0);
    match service.activate_patient(id) {
        Ok(patient) => {
            println!("Patient activated successfully!");
            patient.display_info();
        }
        Err(e) => println!("Error: {}", e),
    }
}

fn doctor_menu(service: &mut DoctorService) {
    loop {
        println!("\n------ DOCTOR MANAGEMENT ------");
        println!("1. Add Doctor");
        println!("2. Display All Doctors");
        println!("3. Search Doctor by ID");
        println!("4. Search Doctor by Specialization");
        println!("5. Update Doctor");
        println!("6. Change Doctor Availability");
        println!("7. Back to Main Menu");
        println!("-------------------------------");

        let choice = read_input("Enter your choice: ");
        
        match choice.trim() {
            "1" => add_doctor(service),
            "2" => service.display_all_doctors(),
            "3" => search_doctor_by_id(service),
            "4" => search_doctor_by_specialization(service),
            "5" => update_doctor(service),
            "6" => change_doctor_availability(service),
            "7" => break,
            _ => println!("Invalid choice."),
        }
    }
}

fn add_doctor(service: &mut DoctorService) {
    println!("\n--- Add New Doctor ---");
    let doctor_id = read_input("Doctor ID: ").parse::<u32>().unwrap_or(0);
    let name = read_input("Name: ");
    let specialization = read_input("Specialization: ");
    let fee = read_input("Consultation Fee: ").parse::<f64>().unwrap_or(0.0);

    match service.add_doctor(doctor_id, name, specialization, fee) {
        Ok(doctor) => {
            println!("Doctor added successfully!");
            doctor.display_info();
        }
        Err(e) => println!("Error: {}", e),
    }
}

fn search_doctor_by_id(service: &DoctorService) {
    let id = read_input("Enter Doctor ID: ").parse::<u32>().unwrap_or(0);
    match service.find_doctor_by_id(id) {
        Some(doctor) => doctor.display_info(),
        None => println!("Doctor not found."),
    }
}

fn search_doctor_by_specialization(service: &DoctorService) {
    let spec = read_input("Enter specialization: ");
    service.display_doctors_by_specialization(&spec);
}

fn update_doctor(service: &mut DoctorService) {
    let id = read_input("Enter Doctor ID: ").parse::<u32>().unwrap_or(0);
    if service.find_doctor_by_id(id).is_none() {
        println!("Doctor not found.");
        return;
    }
    
    println!("Leave blank to keep current value.");
    let name = read_optional("Name: ");
    let specialization = read_optional("Specialization: ");
    let fee = read_optional("Consultation Fee: ").and_then(|s| s.parse::<f64>().ok());

    match service.update_doctor(id, name, specialization, fee) {
        Ok(doctor) => {
            println!("Doctor updated successfully!");
            doctor.display_info();
        }
        Err(e) => println!("Error: {}", e),
    }
}

fn change_doctor_availability(service: &mut DoctorService) {
    let id = read_input("Enter Doctor ID: ").parse::<u32>().unwrap_or(0);
    let available = read_input("Available? (1=Yes, 0=No): ").trim() == "1";
    
    match service.set_doctor_availability(id, available) {
        Ok(doctor) => {
            println!("Doctor availability updated!");
            doctor.display_info();
        }
        Err(e) => println!("Error: {}", e),
    }
}

fn appointment_menu(
    appointment_service: &mut AppointmentService,
    patient_service: &PatientService,
    doctor_service: &DoctorService,
) {
    loop {
        println!("\n------ APPOINTMENT MANAGEMENT ------");
        println!("1. Book Appointment");
        println!("2. Display All Appointments");
        println!("3. Search by Patient ID");
        println!("4. Search by Doctor ID");
        println!("5. Reschedule Appointment");
        println!("6. Cancel Appointment");
        println!("7. Complete Appointment");
        println!("8. Patient Appointment History");
        println!("9. Doctor Appointment History");
        println!("10. Back to Main Menu");
        println!("------------------------------------");

        let choice = read_input("Enter your choice: ");
        
        match choice.trim() {
            "1" => book_appointment(appointment_service, patient_service, doctor_service),
            "2" => appointment_service.display_all_appointments(),
            "3" => search_appointments_by_patient(appointment_service, patient_service),
            "4" => search_appointments_by_doctor(appointment_service, doctor_service),
            "5" => reschedule_appointment(appointment_service, doctor_service),
            "6" => cancel_appointment(appointment_service),
            "7" => complete_appointment(appointment_service),
            "8" => patient_appointment_history(appointment_service, patient_service),
            "9" => doctor_appointment_history(appointment_service, doctor_service),
            "10" => break,
            _ => println!("Invalid choice."),
        }
    }
}

fn book_appointment(
    appointment_service: &mut AppointmentService,
    patient_service: &PatientService,
    doctor_service: &DoctorService,
) {
    println!("\n--- Book New Appointment ---");
    let appointment_id = read_input("Appointment ID: ").parse::<u32>().unwrap_or(0);
    let patient_id = read_input("Patient ID: ").parse::<u32>().unwrap_or(0);
    let doctor_id = read_input("Doctor ID: ").parse::<u32>().unwrap_or(0);
    let date = read_input("Date (YYYY-MM-DD): ");
    let time = read_input("Time (HH:MM): ");

    match appointment_service.book_appointment(
        appointment_id, patient_id, doctor_id, date, time, patient_service, doctor_service
    ) {
        Ok(appointment) => {
            println!("Appointment booked successfully!");
            appointment.display_info();
        }
        Err(e) => println!("Error: {}", e),
    }
}

fn search_appointments_by_patient(
    appointment_service: &AppointmentService,
    patient_service: &PatientService,
) {
    let id = read_input("Enter Patient ID: ").parse::<u32>().unwrap_or(0);
    appointment_service.display_appointments_by_patient(id, patient_service);
}

fn search_appointments_by_doctor(
    appointment_service: &AppointmentService,
    doctor_service: &DoctorService,
) {
    let id = read_input("Enter Doctor ID: ").parse::<u32>().unwrap_or(0);
    appointment_service.display_appointments_by_doctor(id, doctor_service);
}

fn reschedule_appointment(
    appointment_service: &mut AppointmentService,
    doctor_service: &DoctorService,
) {
    let id = read_input("Enter Appointment ID: ").parse::<u32>().unwrap_or(0);
    let new_date = read_input("New Date (YYYY-MM-DD): ");
    let new_time = read_input("New Time (HH:MM): ");

    match appointment_service.reschedule_appointment(id, new_date, new_time, doctor_service) {
        Ok(appointment) => {
            println!("Appointment rescheduled successfully!");
            appointment.display_info();
        }
        Err(e) => println!("Error: {}", e),
    }
}

fn cancel_appointment(appointment_service: &mut AppointmentService) {
    let id = read_input("Enter Appointment ID: ").parse::<u32>().unwrap_or(0);
    match appointment_service.cancel_appointment(id) {
        Ok(appointment) => {
            println!("Appointment cancelled successfully!");
            appointment.display_info();
        }
        Err(e) => println!("Error: {}", e),
    }
}

fn complete_appointment(appointment_service: &mut AppointmentService) {
    let id = read_input("Enter Appointment ID: ").parse::<u32>().unwrap_or(0);
    match appointment_service.complete_appointment(id) {
        Ok(appointment) => {
            println!("Appointment completed successfully!");
            appointment.display_info();
        }
        Err(e) => println!("Error: {}", e),
    }
}

fn patient_appointment_history(
    appointment_service: &AppointmentService,
    patient_service: &PatientService,
) {
    let id = read_input("Enter Patient ID: ").parse::<u32>().unwrap_or(0);
    appointment_service.display_appointments_by_patient(id, patient_service);
}

fn doctor_appointment_history(
    appointment_service: &AppointmentService,
    doctor_service: &DoctorService,
) {
    let id = read_input("Enter Doctor ID: ").parse::<u32>().unwrap_or(0);
    appointment_service.display_appointments_by_doctor(id, doctor_service);
}

fn report_menu(appointment_service: &AppointmentService, doctor_service: &DoctorService) {
    loop {
        println!("\n------ REPORTS ------");
        println!("1. Completed & Cancelled Appointments");
        println!("2. Daily Appointment Report");
        println!("3. Doctor Appointment Statistics");
        println!("4. Total Revenue from Completed Appointments");
        println!("5. Count of Completed Appointments");
        println!("6. Back to Main Menu");
        println!("---------------------");

        let choice = read_input("Enter your choice: ");
        
        match choice.trim() {
            "1" => appointment_service.display_completed_and_cancelled(),
            "2" => {
                let date = read_input("Enter date (YYYY-MM-DD): ");
                appointment_service.display_daily_report(&date);
            }
            "3" => appointment_service.display_doctor_statistics(doctor_service),
            "4" => {
                let revenue = appointment_service.calculate_total_revenue(doctor_service);
                println!("\nTotal Revenue from Completed Appointments: ${:.2}", revenue);
            }
            "5" => {
                let count = appointment_service.count_completed_appointments();
                println!("\nTotal Completed Appointments: {}", count);
            }
            "6" => break,
            _ => println!("Invalid choice."),
        }
    }
}

fn read_input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}