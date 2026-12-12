use std::io::{self, Write};
use std::str::FromStr;

use hospital_management::errors::HospitalError;
use hospital_management::models::{Appointment, AppointmentStatus, Doctor, Gender, Patient, PatientStatus};
use hospital_management::services::{DoctorUpdate, Hospital, PatientUpdate};
use hospital_management::traits::{print_all, print_refs, DisplayInfo};

fn prompt(label: &str) -> String {
    print!("{}", label);
    io::stdout().flush().expect("Failed to flush output");
    let mut line = String::new();
    match io::stdin().read_line(&mut line) {
        Ok(0) | Err(_) => {
            println!();
            std::process::exit(0);
        }
        Ok(_) => {}
    }
    line.trim().to_string()
}

fn ask<T: FromStr>(label: &str, what: &str) -> Option<T> {
    match prompt(label).parse::<T>() {
        Ok(value) => Some(value),
        Err(_) => {
            println!("Error: invalid {}.", what);
            None
        }
    }
}

fn ask_optional<T: FromStr>(label: &str, what: &str) -> Result<Option<T>, ()> {
    let text = prompt(label);
    if text.is_empty() {
        return Ok(None);
    }
    match text.parse::<T>() {
        Ok(value) => Ok(Some(value)),
        Err(_) => {
            println!("Error: invalid {}.", what);
            Err(())
        }
    }
}

fn ask_gender(label: &str) -> Option<Gender> {
    let gender = Gender::from_text(&prompt(label));
    if gender.is_none() {
        println!("Error: gender must be M, F or O.");
    }
    gender
}

fn optional_text(label: &str) -> Option<String> {
    let text = prompt(label);
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

fn show<T>(result: Result<T, HospitalError>, success: &str) {
    match result {
        Ok(_) => println!("{}", success),
        Err(error) => println!("Error: {}", error),
    }
}

fn print_menu(title: &str, options: &[&str]) {
    println!();
    println!("========================================");
    println!("{}", title);
    println!("========================================");
    for (index, option) in options.iter().enumerate() {
        println!("{}. {}", index + 1, option);
    }
}

fn register_patient(hospital: &mut Hospital) {
    let Some(id) = ask::<u32>("Patient ID: ", "patient ID") else { return };
    let name = prompt("Name: ");
    let Some(age) = ask::<u8>("Age: ", "age") else { return };
    let phone = prompt("Phone (10 digits): ");
    let Some(gender) = ask_gender("Gender (M/F/O): ") else { return };
    let patient = Patient::new(id, &name, age, &phone, gender);
    show(hospital.patients.register(patient), "Patient registered successfully.");
}

fn update_patient(hospital: &mut Hospital) {
    let Some(id) = ask::<u32>("Patient ID to update: ", "patient ID") else { return };
    if hospital.patients.find(id).is_none() {
        println!("Error: {}", HospitalError::PatientNotFound(id));
        return;
    }
    println!("(Press Enter to keep the current value)");
    let name = optional_text("New name: ");
    let Ok(age) = ask_optional::<u8>("New age: ", "age") else { return };
    let phone = optional_text("New phone: ");
    let gender_text = prompt("New gender (M/F/O): ");
    let gender = if gender_text.is_empty() {
        None
    } else {
        match Gender::from_text(&gender_text) {
            Some(g) => Some(g),
            None => {
                println!("Error: gender must be M, F or O.");
                return;
            }
        }
    };
    let changes = PatientUpdate { name, age, phone, gender };
    show(hospital.patients.update(id, changes), "Patient updated successfully.");
}

fn patient_menu(hospital: &mut Hospital) {
    loop {
        print_menu(
            "PATIENT MANAGEMENT",
            &[
                "Register Patient",
                "Display All Patients",
                "Search Patient by ID",
                "Search Patients by Name",
                "Update Patient",
                "Deactivate Patient",
                "Display Active Patients",
                "Display Inactive Patients",
                "Back",
            ],
        );
        match prompt("Enter your choice: ").as_str() {
            "1" => register_patient(hospital),
            "2" => print_all(hospital.patients.all()),
            "3" => {
                if let Some(id) = ask::<u32>("Patient ID: ", "patient ID") {
                    match hospital.patients.find(id) {
                        Some(patient) => DisplayInfo::display_info(patient),
                        None => println!("Patient with ID {} does not exist.", id),
                    }
                }
            }
            "4" => {
                let query = prompt("Name (or part of it): ");
                print_refs(&hospital.patients.search_by_name(&query));
            }
            "5" => update_patient(hospital),
            "6" => {
                if let Some(id) = ask::<u32>("Patient ID to deactivate: ", "patient ID") {
                    show(hospital.patients.deactivate(id), "Patient deactivated.");
                }
            }
            "7" => print_refs(&hospital.patients.with_status(PatientStatus::Active)),
            "8" => print_refs(&hospital.patients.with_status(PatientStatus::Inactive)),
            "9" => break,
            _ => println!("Invalid choice. Please enter a number from 1 to 9."),
        }
    }
}

fn add_doctor(hospital: &mut Hospital) {
    let Some(id) = ask::<u32>("Doctor ID: ", "doctor ID") else { return };
    let name = prompt("Name: ");
    let specialization = prompt("Specialization: ");
    let Some(fee) = ask::<f64>("Consultation fee: ", "fee") else { return };
    let availability = prompt("Available? (y/n): ").to_lowercase() == "y";
    let doctor = Doctor::new(id, &name, &specialization, fee, availability);
    show(hospital.doctors.add(doctor), "Doctor added successfully.");
}

fn update_doctor(hospital: &mut Hospital) {
    let Some(id) = ask::<u32>("Doctor ID to update: ", "doctor ID") else { return };
    if hospital.doctors.find(id).is_none() {
        println!("Error: {}", HospitalError::DoctorNotFound(id));
        return;
    }
    println!("(Press Enter to keep the current value)");
    let name = optional_text("New name: ");
    let specialization = optional_text("New specialization: ");
    let Ok(consultation_fee) = ask_optional::<f64>("New consultation fee: ", "fee") else { return };
    let changes = DoctorUpdate { name, specialization, consultation_fee };
    show(hospital.doctors.update(id, changes), "Doctor updated successfully.");
}

fn doctor_menu(hospital: &mut Hospital) {
    loop {
        print_menu(
            "DOCTOR MANAGEMENT",
            &[
                "Add Doctor",
                "Display All Doctors",
                "Search Doctor by ID",
                "Search Doctors by Specialization",
                "Display Doctors by Specialization",
                "Update Doctor",
                "Change Doctor Availability",
                "Back",
            ],
        );
        match prompt("Enter your choice: ").as_str() {
            "1" => add_doctor(hospital),
            "2" => print_all(hospital.doctors.all()),
            "3" => {
                if let Some(id) = ask::<u32>("Doctor ID: ", "doctor ID") {
                    match hospital.doctors.find(id) {
                        Some(doctor) => DisplayInfo::display_info(doctor),
                        None => println!("Doctor with ID {} does not exist.", id),
                    }
                }
            }
            "4" => {
                let query = prompt("Specialization (or part of it): ");
                print_refs(&hospital.doctors.search_by_specialization(&query));
            }
            "5" => {
                let specializations = hospital.doctors.specializations();
                if specializations.is_empty() {
                    println!("No records found.");
                }
                for specialization in specializations {
                    println!("--- {} ---", specialization);
                    print_refs(&hospital.doctors.list_by_specialization(&specialization));
                }
            }
            "6" => update_doctor(hospital),
            "7" => {
                if let Some(id) = ask::<u32>("Doctor ID: ", "doctor ID") {
                    let available = prompt("Available? (y/n): ").to_lowercase() == "y";
                    show(
                        hospital.doctors.set_availability(id, available),
                        "Doctor availability updated.",
                    );
                }
            }
            "8" => break,
            _ => println!("Invalid choice. Please enter a number from 1 to 8."),
        }
    }
}

fn book_appointment(hospital: &mut Hospital) {
    let id_text = prompt("Appointment ID (press Enter for automatic): ");
    let appointment_id = if id_text.is_empty() {
        hospital.next_appointment_id()
    } else {
        match id_text.parse::<u32>() {
            Ok(id) => id,
            Err(_) => {
                println!("Error: invalid appointment ID.");
                return;
            }
        }
    };
    let Some(patient_id) = ask::<u32>("Patient ID: ", "patient ID") else { return };
    let Some(doctor_id) = ask::<u32>("Doctor ID: ", "doctor ID") else { return };
    let date = prompt("Date (YYYY-MM-DD): ");
    let time = prompt("Time (HH:MM): ");
    let appointment = Appointment::new(appointment_id, patient_id, doctor_id, &date, &time);
    let result = hospital
        .appointments
        .book(appointment, &hospital.patients, &hospital.doctors);
    match result {
        Ok(()) => println!("Appointment {} booked successfully.", appointment_id),
        Err(error) => println!("Error: {}", error),
    }
}

fn appointment_menu(hospital: &mut Hospital) {
    loop {
        print_menu(
            "APPOINTMENT MANAGEMENT",
            &[
                "Book Appointment",
                "View All Appointments",
                "Search Appointments by Patient ID",
                "Search Appointments by Doctor ID",
                "Reschedule Appointment",
                "Cancel Appointment",
                "Complete Appointment",
                "Appointment History for Patient",
                "Appointment History for Doctor",
                "Back",
            ],
        );
        match prompt("Enter your choice: ").as_str() {
            "1" => book_appointment(hospital),
            "2" => print_all(hospital.appointments.all()),
            "3" => {
                if let Some(id) = ask::<u32>("Patient ID: ", "patient ID") {
                    print_refs(&hospital.appointments.by_patient(id));
                }
            }
            "4" => {
                if let Some(id) = ask::<u32>("Doctor ID: ", "doctor ID") {
                    print_refs(&hospital.appointments.by_doctor(id));
                }
            }
            "5" => {
                if let Some(id) = ask::<u32>("Appointment ID: ", "appointment ID") {
                    let date = prompt("New date (YYYY-MM-DD): ");
                    let time = prompt("New time (HH:MM): ");
                    show(
                        hospital.appointments.reschedule(id, &date, &time),
                        "Appointment rescheduled successfully.",
                    );
                }
            }
            "6" => {
                if let Some(id) = ask::<u32>("Appointment ID: ", "appointment ID") {
                    show(hospital.appointments.cancel(id), "Appointment cancelled.");
                }
            }
            "7" => {
                if let Some(id) = ask::<u32>("Appointment ID: ", "appointment ID") {
                    show(hospital.appointments.complete(id), "Appointment completed.");
                }
            }
            "8" => {
                if let Some(id) = ask::<u32>("Patient ID: ", "patient ID") {
                    let history = hospital
                        .appointments
                        .history_for_patient(id, &hospital.patients, &hospital.doctors);
                    print_all(&history);
                }
            }
            "9" => {
                if let Some(id) = ask::<u32>("Doctor ID: ", "doctor ID") {
                    let history = hospital
                        .appointments
                        .history_for_doctor(id, &hospital.patients, &hospital.doctors);
                    print_all(&history);
                }
            }
            "10" => break,
            _ => println!("Invalid choice. Please enter a number from 1 to 10."),
        }
    }
}

fn report_menu(hospital: &Hospital) {
    loop {
        print_menu(
            "REPORTS",
            &[
                "Completed and Cancelled Appointments",
                "Count of Completed Appointments",
                "Cancelled Appointments",
                "Total Revenue from Completed Appointments",
                "Back",
            ],
        );
        match prompt("Enter your choice: ").as_str() {
            "1" => {
                println!("--- Completed ---");
                print_refs(&hospital.appointments.with_status(AppointmentStatus::Completed));
                println!("--- Cancelled ---");
                print_refs(&hospital.appointments.with_status(AppointmentStatus::Cancelled));
            }
            "2" => println!(
                "Completed appointments: {}",
                hospital.appointments.completed_count()
            ),
            "3" => print_refs(&hospital.appointments.with_status(AppointmentStatus::Cancelled)),
            "4" => println!(
                "Total revenue: {:.2}",
                hospital
                    .appointments
                    .total_revenue(&hospital.patients, &hospital.doctors)
            ),
            "5" => break,
            _ => println!("Invalid choice. Please enter a number from 1 to 5."),
        }
    }
}

fn load_sample_data(hospital: &mut Hospital) {
    let patients = [
        Patient::new(1, "Asha Roy", 34, "9830012345", Gender::Female),
        Patient::new(2, "Rahul Das", 41, "9830054321", Gender::Male),
    ];
    for patient in patients {
        show(hospital.patients.register(patient), "Sample patient registered.");
    }
    let doctors = [
        Doctor::new(1, "Dr. Sen", "Cardiology", 800.0, true),
        Doctor::new(2, "Dr. Iyer", "Dermatology", 600.0, true),
    ];
    for doctor in doctors {
        show(hospital.doctors.add(doctor), "Sample doctor added.");
    }
    let appointment = Appointment::new(1, 1, 1, "2026-12-15", "10:00");
    let result = hospital
        .appointments
        .book(appointment, &hospital.patients, &hospital.doctors);
    show(result, "Sample appointment booked.");
}

fn main() {
    let mut hospital = Hospital::new();

    loop {
        print_menu(
            "HOSPITAL MANAGEMENT SYSTEM",
            &[
                "Patient Management",
                "Doctor Management",
                "Appointment Management",
                "Reports",
                "Load Sample Data",
                "Exit",
            ],
        );
        match prompt("Enter your choice: ").as_str() {
            "1" => patient_menu(&mut hospital),
            "2" => doctor_menu(&mut hospital),
            "3" => appointment_menu(&mut hospital),
            "4" => report_menu(&hospital),
            "5" => load_sample_data(&mut hospital),
            "6" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid choice. Please enter a number from 1 to 6."),
        }
    }
}
