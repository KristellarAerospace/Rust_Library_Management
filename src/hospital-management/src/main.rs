mod models;
mod services;
mod traits;
mod errors;
mod storage;

use std::io::{self, Write};
use crate::models::patient::{Patient, Gender, PatientStatus};
use crate::models::doctor::Doctor;
use crate::models::appointment::{Appointment, AppointmentStatus};
use crate::storage::Hospital;
use crate::traits::DisplayInfo;
use crate::errors::HospitalError;

fn input(message: &str) -> String {
    print!("{}", message);
    if io::stdout().flush().is_err() {
        std::process::exit(1);
    }
    let mut value = String::new();
    match io::stdin().read_line(&mut value) {
        Ok(0) | Err(_) => std::process::exit(0),
        Ok(_) => value.trim().to_string(),
    }
}

fn number(message: &str) -> u32 {
    loop {
        match input(message).parse::<u32>() {
            Ok(n) => return n,
            Err(_) => println!("Enter a valid number"),
        }
    }
}

fn read_age() -> u8 {
    loop {
        let age = number("Age: ");
        if age <= 120 {
            return age as u8;
        }
        println!("Enter an age between 0 and 120");
    }
}

fn read_fee() -> f64 {
    loop {
        match input("Consultation fee: ").parse::<f64>() {
            Ok(fee) => {
                if fee.is_finite() && fee >= 0.0 {
                    return fee;
                }
            }
            Err(_) => {}
        }
        println!("Enter a valid fee");
    }
}

fn read_gender() -> Gender {
    loop {
        match number("Gender (1. Male, 2. Female, 3. Other): ") {
            1 => return Gender::Male,
            2 => return Gender::Female,
            3 => return Gender::Other,
            _ => println!("Invalid choice"),
        }
    }
}

fn read_availability() -> bool {
    loop {
        match number("Availability (1. Yes, 2. No): ") {
            1 => return true,
            2 => return false,
            _ => println!("Invalid choice"),
        }
    }
}

fn read_patient() -> Patient {
    Patient {
        patient_id: number("Patient ID: "),
        name: input("Name: "),
        age: read_age(),
        phone: input("Phone: "),
        gender: read_gender(),
        status: PatientStatus::Active,
    }
}

fn read_doctor() -> Doctor {
    Doctor {
        doctor_id: number("Doctor ID: "),
        name: input("Name: "),
        specialization: input("Specialization: "),
        consultation_fee: read_fee(),
        availability: true,
    }
}

fn read_appointment() -> Appointment {
    Appointment {
        appointment_id: number("Appointment ID: "),
        patient_id: number("Patient ID: "),
        doctor_id: number("Doctor ID: "),
        appointment_date: input("Date (YYYY-MM-DD): "),
        appointment_time: input("Time (HH:MM): "),
        status: AppointmentStatus::Scheduled,
    }
}

fn show_result(result: Result<(), HospitalError>, message: &str) {
    match result {
        Ok(()) => println!("{}", message),
        Err(error) => println!("Error: {}", error.message()),
    }
}

fn show_patients(patients: Vec<&Patient>) {
    if patients.is_empty() {
        println!("No patients found");
    }
    for p in patients {
        p.display_info();
    }
}

fn show_doctors(doctors: Vec<&Doctor>) {
    if doctors.is_empty() {
        println!("No doctors found");
    }
    for d in doctors {
        d.display_info();
    }
}

fn show_appointments(appointments: Vec<&Appointment>) {
    if appointments.is_empty() {
        println!("No appointments found");
    }
    for a in appointments {
        a.display_info();
    }
}

fn patient_menu(hospital: &mut Hospital) {
    loop {
        println!("\n--- Patient Management ---");
        println!("1. Register patient");
        println!("2. Display all patients");
        println!("3. Search by ID");
        println!("4. Search by name");
        println!("5. Update patient");
        println!("6. Deactivate patient");
        println!("7. Display active patients");
        println!("8. Display inactive patients");
        println!("0. Back");
        match number("Choice: ") {
            1 => show_result(hospital.register_patient(read_patient()), "Patient registered"),
            2 => show_patients(hospital.patients.iter().collect()),
            3 => {
                let id = number("Patient ID: ");
                match hospital.search_patient(id) {
                    Some(p) => p.display_info(),
                    None => println!("Patient not found"),
                }
            }
            4 => {
                let name = input("Name: ");
                show_patients(hospital.search_patient_name(&name));
            }
            5 => show_result(hospital.update_patient(read_patient()), "Patient updated"),
            6 => {
                let id = number("Patient ID: ");
                show_result(hospital.deactivate_patient(id), "Patient deactivated");
            }
            7 => show_patients(hospital.patients_by_status(PatientStatus::Active)),
            8 => show_patients(hospital.patients_by_status(PatientStatus::Inactive)),
            0 => break,
            _ => println!("Invalid choice"),
        }
    }
}

fn doctor_menu(hospital: &mut Hospital) {
    loop {
        println!("\n--- Doctor Management ---");
        println!("1. Add doctor");
        println!("2. Display all doctors");
        println!("3. Search by ID");
        println!("4. Search / display by specialization");
        println!("5. Update doctor");
        println!("6. Change availability");
        println!("0. Back");
        match number("Choice: ") {
            1 => {
                let mut doctor = read_doctor();
                doctor.availability = read_availability();
                show_result(hospital.add_doctor(doctor), "Doctor added");
            }
            2 => show_doctors(hospital.doctors.iter().collect()),
            3 => {
                let id = number("Doctor ID: ");
                match hospital.search_doctor(id) {
                    Some(d) => d.display_info(),
                    None => println!("Doctor not found"),
                }
            }
            4 => {
                let specialization = input("Specialization: ");
                show_doctors(hospital.doctors_by_specialization(&specialization));
            }
            5 => show_result(hospital.update_doctor(read_doctor()), "Doctor updated"),
            6 => {
                let id = number("Doctor ID: ");
                let available = read_availability();
                show_result(hospital.change_availability(id, available), "Availability updated");
            }
            0 => break,
            _ => println!("Invalid choice"),
        }
    }
}

fn appointment_menu(hospital: &mut Hospital) {
    loop {
        println!("\n--- Appointment Management ---");
        println!("1. Book appointment");
        println!("2. Display all appointments");
        println!("3. Search / history by patient ID");
        println!("4. Search / history by doctor ID");
        println!("5. Reschedule appointment");
        println!("6. Cancel appointment");
        println!("7. Complete appointment");
        println!("0. Back");
        match number("Choice: ") {
            1 => show_result(hospital.book_appointment(read_appointment()), "Appointment booked"),
            2 => show_appointments(hospital.appointments.iter().collect()),
            3 => {
                let id = number("Patient ID: ");
                show_appointments(hospital.appointments_by_patient(id));
            }
            4 => {
                let id = number("Doctor ID: ");
                show_appointments(hospital.appointments_by_doctor(id));
            }
            5 => {
                let id = number("Appointment ID: ");
                let date = input("New date (YYYY-MM-DD): ");
                let time = input("New time (HH:MM): ");
                show_result(hospital.reschedule_appointment(id, date, time), "Appointment rescheduled");
            }
            6 => {
                let id = number("Appointment ID: ");
                show_result(hospital.cancel_appointment(id), "Appointment cancelled");
            }
            7 => {
                let id = number("Appointment ID: ");
                show_result(hospital.complete_appointment(id), "Appointment completed");
            }
            0 => break,
            _ => println!("Invalid choice"),
        }
    }
}

fn report_menu(hospital: &Hospital) {
    loop {
        println!("\n--- Reports ---");
        println!("1. Completed and cancelled appointments");
        println!("2. Count completed appointments");
        println!("3. Display cancelled appointments");
        println!("4. Total revenue");
        println!("5. Daily report");
        println!("6. Doctor-wise statistics");
        println!("0. Back");
        match number("Choice: ") {
            1 => {
                println!("Completed:");
                show_appointments(hospital.appointments_by_status(AppointmentStatus::Completed));
                println!("Cancelled:");
                show_appointments(hospital.appointments_by_status(AppointmentStatus::Cancelled));
            }
            2 => println!("Completed: {}", hospital.appointments_by_status(AppointmentStatus::Completed).len()),
            3 => show_appointments(hospital.appointments_by_status(AppointmentStatus::Cancelled)),
            4 => println!("Total revenue: {:.2}", hospital.total_revenue()),
            5 => {
                let date = input("Date (YYYY-MM-DD): ");
                show_appointments(hospital.appointments_by_date(&date));
            }
            6 => {
                for d in &hospital.doctors {
                    let appointments = hospital.appointments_by_doctor(d.doctor_id);
                    let mut scheduled = 0;
                    let mut completed = 0;
                    let mut cancelled = 0;
                    for a in appointments {
                        match a.status {
                            AppointmentStatus::Scheduled => scheduled += 1,
                            AppointmentStatus::Completed => completed += 1,
                            AppointmentStatus::Cancelled => cancelled += 1,
                        }
                    }
                    println!("{} | Scheduled: {} | Completed: {} | Cancelled: {}", d.name, scheduled, completed, cancelled);
                }
            }
            0 => break,
            _ => println!("Invalid choice"),
        }
    }
}

fn main() {
    let mut hospital = Hospital::new();
    loop {
        println!("\n=== Hospital Management System ===");
        println!("1. Patient Management");
        println!("2. Doctor Management");
        println!("3. Appointment Management");
        println!("4. Reports");
        println!("0. Exit");
        match number("Choice: ") {
            1 => patient_menu(&mut hospital),
            2 => doctor_menu(&mut hospital),
            3 => appointment_menu(&mut hospital),
            4 => report_menu(&hospital),
            0 => {
                println!("Goodbye");
                break;
            }
            _ => println!("Invalid choice"),
        }
    }
}
