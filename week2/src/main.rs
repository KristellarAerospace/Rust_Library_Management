
use std::io;

mod errors;
mod traits;
mod storage;

mod models;
mod services;

use crate::models::patient::Patient;
use crate::models::doctor::Doctor;
use crate::models::appointment::Appointment;

use crate::services::patient_service;
use crate::services::doctor_service;
use crate::services::appointment_services;

fn get_input() -> String {
    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    input.trim().to_string()
}


fn patient_menu(patients: &mut Vec<Patient>) {
    loop {
        println!("\n========== PATIENT MANAGEMENT ==========");
        println!("1. Register Patient");
        println!("2. Display All Patients");
        println!("3. Search Patient By ID");
        println!("4. Search Patient By Name");
        println!("5. Update Patient");
        println!("6. Deactivate Patient");
        println!("7. Display Patients By Status");
        println!("8. Display Active Patients");
        println!("9. Back to Main Menu");
        println!("Enter your choice:");

        match get_input().parse::<u32>() {
            Ok(1) => patient_service::register_patient(patients),
            Ok(2) => patient_service::display_all_patients(patients),
            Ok(3) => patient_service::search_by_id(patients),
            Ok(4) => patient_service::search_by_name(patients),
            Ok(5) => patient_service::update_patient(patients),
            Ok(6) => patient_service::deactivate_patient(patients),
            Ok(7) => patient_service::display_by_status(patients),
            Ok(8) => patient_service::display_active(patients),
            Ok(9) => break,
            _ => println!("Invalid choice! Please enter 1 to 9."),
        }
    }
}


fn doctor_menu(doctors: &mut Vec<Doctor>) {
    loop {
        println!("\n========== DOCTOR MANAGEMENT ==========");
        println!("1. Add Doctor");
        println!("2. Display All Doctors");
        println!("3. Search Doctor By ID");
        println!("4. Search Doctor By Specialization");
        println!("5. Display Doctors By Specialization");
        println!("6. Update Doctor");
        println!("7. Change Doctor Availability");
        println!("8. Back to Main Menu");
        println!("Enter your choice:");

        match get_input().parse::<u32>() {
            Ok(1) => doctor_service::add_doctor(doctors),
            Ok(2) => doctor_service::display_all_doctors(doctors),
            Ok(3) => doctor_service::search_doctor_by_id(doctors),
            Ok(4) => doctor_service::search_doctor_by_specialization(doctors),
            Ok(5) => doctor_service::display_doctors_by_specialization(doctors),
            Ok(6) => doctor_service::update_doctor(doctors),
            Ok(7) => doctor_service::change_doctor_availability(doctors),
            Ok(8) => break,
            _ => println!("Invalid choice! Please enter 1 to 8."),
        }
    }
}


fn appointment_menu(
    appointments: &mut Vec<Appointment>,
    patients: &Vec<Patient>,
    doctors: &Vec<Doctor>,
) {
    loop {
        println!("\n========== APPOINTMENT MANAGEMENT ==========");
        println!("1. Book Appointment");
        println!("2. View All Appointments");
        println!("3. Search By Patient ID");
        println!("4. Search By Doctor ID");
        println!("5. Reschedule Appointment");
        println!("6. Cancel Appointment");
        println!("7. Complete Appointment");
        println!("8. Patient Appointment History");
        println!("9. Doctor Appointment History");
        println!("10. Back to Main Menu");
        println!("Enter your choice:");

        match get_input().parse::<u32>() {
            Ok(1) => appointment_services::book_appointment(
                appointments,
                patients,
                doctors,
            ),

            Ok(2) => appointment_services::view_all_appointments(appointments),

            Ok(3) => appointment_services::search_by_patient_id(appointments),

            Ok(4) => appointment_services::search_by_doctor_id(appointments),

            Ok(5) => appointment_services::reschedule_appointment(appointments),

            Ok(6) => appointment_services::cancel_appointment(appointments),

            Ok(7) => appointment_services::complete_appointment(appointments),

            Ok(8) => appointment_services::patient_appointment_history(appointments),

            Ok(9) => appointment_services::doctor_appointment_history(appointments),

            Ok(10) => break,

            _ => println!("Invalid choice! Please enter 1 to 10."),
        }
    }
}

fn main() {
    
    let mut patients: Vec<Patient> = Vec::new();
    let mut doctors: Vec<Doctor> = Vec::new();
    let mut appointments: Vec<Appointment> = Vec::new();

    loop {
        println!("\n==========================================");
        println!(" HOSPITAL APPOINTMENT & PATIENT MANAGEMENT");
        println!("==========================================");
        println!("1. Patient Management");
        println!("2. Doctor Management");
        println!("3. Appointment Management");
        println!("4. Exit");
        println!("Enter your choice:");

        match get_input().parse::<u32>() {
            Ok(1) => patient_menu(&mut patients),

            Ok(2) => doctor_menu(&mut doctors),

            Ok(3) => appointment_menu(
                &mut appointments,
                &patients,
                &doctors,
            ),

            Ok(4) => {
                println!("Thank you for using Hospital Management System!");
                break;
            }

            _ => println!("Invalid choice! Please enter 1 to 4."),
        }
    }
}
