use std::io::{self, Write};

use hospital_management::models::{Appointment, Doctor, Gender, Patient};
use hospital_management::services::{appointment_service, doctor_service, patient_service};
use hospital_management::storage::HospitalStorage;
use hospital_management::traits::DisplayInfo;

fn read_line(prompt: &str) -> String {
    print!("{prompt}");
    let _ = io::stdout().flush();
    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_err() {
        return String::new();
    }
    input.trim().to_string()
}

fn read_u32(prompt: &str) -> Result<u32, String> {
    let input = read_line(prompt);
    input
        .parse::<u32>()
        .map_err(|_| format!("Invalid positive integer: '{input}'"))
}

fn read_u8(prompt: &str) -> Result<u8, String> {
    let input = read_line(prompt);
    input
        .parse::<u8>()
        .map_err(|_| format!("Invalid age number: '{input}'"))
}

fn read_f64(prompt: &str) -> Result<f64, String> {
    let input = read_line(prompt);
    input
        .parse::<f64>()
        .map_err(|_| format!("Invalid decimal number: '{input}'"))
}

fn read_bool(prompt: &str) -> Result<bool, String> {
    let input = read_line(prompt).to_lowercase();
    match input.as_str() {
        "true" | "t" | "yes" | "y" | "1" => Ok(true),
        "false" | "f" | "no" | "n" | "0" => Ok(false),
        _ => Err(format!(
            "Invalid boolean '{input}'. Enter yes/no or true/false."
        )),
    }
}

fn read_gender(prompt: &str) -> Result<Gender, String> {
    let input = read_line(prompt).to_lowercase();
    match input.as_str() {
        "male" | "m" | "1" => Ok(Gender::Male),
        "female" | "f" | "2" => Ok(Gender::Female),
        "other" | "o" | "3" => Ok(Gender::Other),
        _ => Err(format!(
            "Invalid gender '{input}'. Choose Male (M), Female (F), or Other (O)."
        )),
    }
}

fn print_main_menu() {
    println!();
    println!("=== Hospital Appointment & Patient Management System ===");
    println!("1. Patient Management");
    println!("2. Doctor Management");
    println!("3. Appointment Management");
    println!("4. Operational Reports");
    println!("0. Exit");
}

fn handle_patient_menu(storage: &mut HospitalStorage) {
    loop {
        println!();
        println!("--- Patient Management ---");
        println!("1. Register a new patient");
        println!("2. Display all patients");
        println!("3. Search patient by ID");
        println!("4. Search patients by name");
        println!("5. Update patient details");
        println!("6. Deactivate a patient");
        println!("7. Display active and inactive patients");
        println!("8. Find and display all active patients");
        println!("9. Display patients sorted by name");
        println!("0. Back to main menu");

        match read_line("Select option: ").as_str() {
            "1" => {
                let patient_id = match read_u32("Patient ID: ") {
                    Ok(v) => v,
                    Err(e) => {
                        println!("Error: {e}");
                        continue;
                    }
                };
                let name = read_line("Name: ");
                let age = match read_u8("Age: ") {
                    Ok(v) => v,
                    Err(e) => {
                        println!("Error: {e}");
                        continue;
                    }
                };
                let phone = read_line("Phone: ");
                let gender = match read_gender("Gender (Male/Female/Other): ") {
                    Ok(v) => v,
                    Err(e) => {
                        println!("Error: {e}");
                        continue;
                    }
                };
                let patient = Patient::new(patient_id, name, age, phone, gender);
                match patient_service::register_patient(storage, patient) {
                    Ok(()) => println!("Patient registered successfully."),
                    Err(e) => println!("Error: {e}"),
                }
            }
            "2" => {
                let patients = patient_service::get_all_patients(storage);
                if patients.is_empty() {
                    println!("No patients registered.");
                } else {
                    for patient in patients {
                        patient.display_info();
                    }
                }
            }
            "3" => {
                let patient_id = match read_u32("Enter Patient ID: ") {
                    Ok(v) => v,
                    Err(e) => {
                        println!("Error: {e}");
                        continue;
                    }
                };
                match patient_service::search_patient_by_id(storage, patient_id) {
                    Some(patient) => patient.display_info(),
                    None => println!("Patient with ID {patient_id} not found."),
                }
            }
            "4" => {
                let query = read_line("Enter name to search: ");
                let results = patient_service::search_patients_by_name(storage, &query);
                if results.is_empty() {
                    println!("No matching patients found.");
                } else {
                    for patient in results {
                        patient.display_info();
                    }
                }
            }
            "5" => {
                let patient_id = match read_u32("Patient ID to update: ") {
                    Ok(v) => v,
                    Err(e) => {
                        println!("Error: {e}");
                        continue;
                    }
                };
                let name = read_line("New Name: ");
                let age = match read_u8("New Age: ") {
                    Ok(v) => v,
                    Err(e) => {
                        println!("Error: {e}");
                        continue;
                    }
                };
                let phone = read_line("New Phone: ");
                let gender = match read_gender("New Gender (Male/Female/Other): ") {
                    Ok(v) => v,
                    Err(e) => {
                        println!("Error: {e}");
                        continue;
                    }
                };
                match patient_service::update_patient(storage, patient_id, name, age, phone, gender)
                {
                    Ok(()) => println!("Patient updated successfully."),
                    Err(e) => println!("Error: {e}"),
                }
            }
            "6" => {
                let patient_id = match read_u32("Patient ID to deactivate: ") {
                    Ok(v) => v,
                    Err(e) => {
                        println!("Error: {e}");
                        continue;
                    }
                };
                match patient_service::deactivate_patient(storage, patient_id) {
                    Ok(()) => println!("Patient deactivated successfully."),
                    Err(e) => println!("Error: {e}"),
                }
            }
            "7" => {
                let active = patient_service::find_active_patients(storage);
                let inactive = patient_service::find_inactive_patients(storage);
                println!("-- Active Patients ({}) --", active.len());
                if active.is_empty() {
                    println!("None");
                } else {
                    for patient in active {
                        patient.display_info();
                    }
                }
                println!("-- Inactive Patients ({}) --", inactive.len());
                if inactive.is_empty() {
                    println!("None");
                } else {
                    for patient in inactive {
                        patient.display_info();
                    }
                }
            }
            "8" => {
                let active = patient_service::find_active_patients(storage);
                if active.is_empty() {
                    println!("No active patients found.");
                } else {
                    for patient in active {
                        patient.display_info();
                    }
                }
            }
            "9" => {
                let sorted = patient_service::get_patients_sorted_by_name(storage);
                if sorted.is_empty() {
                    println!("No patients registered.");
                } else {
                    for patient in sorted {
                        patient.display_info();
                    }
                }
            }
            "0" => break,
            _ => println!("Invalid selection. Please try again."),
        }
    }
}

fn handle_doctor_menu(storage: &mut HospitalStorage) {
    loop {
        println!();
        println!("--- Doctor Management ---");
        println!("1. Add a doctor");
        println!("2. Display all doctors");
        println!("3. Search doctor by ID");
        println!("4. Search/display doctors by specialization");
        println!("5. Update doctor information");
        println!("6. Change doctor availability");
        println!("0. Back to main menu");

        match read_line("Select option: ").as_str() {
            "1" => {
                let doctor_id = match read_u32("Doctor ID: ") {
                    Ok(v) => v,
                    Err(e) => {
                        println!("Error: {e}");
                        continue;
                    }
                };
                let name = read_line("Name: ");
                let specialization = read_line("Specialization: ");
                let consultation_fee = match read_f64("Consultation Fee: ") {
                    Ok(v) => v,
                    Err(e) => {
                        println!("Error: {e}");
                        continue;
                    }
                };
                let availability = match read_bool("Available (yes/no): ") {
                    Ok(v) => v,
                    Err(e) => {
                        println!("Error: {e}");
                        continue;
                    }
                };
                let doctor = Doctor::new(
                    doctor_id,
                    name,
                    specialization,
                    consultation_fee,
                    availability,
                );
                match doctor_service::add_doctor(storage, doctor) {
                    Ok(()) => println!("Doctor added successfully."),
                    Err(e) => println!("Error: {e}"),
                }
            }
            "2" => {
                let doctors = doctor_service::get_all_doctors(storage);
                if doctors.is_empty() {
                    println!("No doctors available.");
                } else {
                    for doctor in doctors {
                        doctor.display_info();
                    }
                }
            }
            "3" => {
                let doctor_id = match read_u32("Enter Doctor ID: ") {
                    Ok(v) => v,
                    Err(e) => {
                        println!("Error: {e}");
                        continue;
                    }
                };
                match doctor_service::search_doctor_by_id(storage, doctor_id) {
                    Some(doctor) => doctor.display_info(),
                    None => println!("Doctor with ID {doctor_id} not found."),
                }
            }
            "4" => {
                let query = read_line("Enter specialization: ");
                let results = doctor_service::search_doctors_by_specialization(storage, &query);
                if results.is_empty() {
                    println!("No doctors found for specialization '{query}'.");
                } else {
                    for doctor in results {
                        doctor.display_info();
                    }
                }
            }
            "5" => {
                let doctor_id = match read_u32("Doctor ID to update: ") {
                    Ok(v) => v,
                    Err(e) => {
                        println!("Error: {e}");
                        continue;
                    }
                };
                let name = read_line("New Name: ");
                let specialization = read_line("New Specialization: ");
                let consultation_fee = match read_f64("New Consultation Fee: ") {
                    Ok(v) => v,
                    Err(e) => {
                        println!("Error: {e}");
                        continue;
                    }
                };
                let availability = match read_bool("Available (yes/no): ") {
                    Ok(v) => v,
                    Err(e) => {
                        println!("Error: {e}");
                        continue;
                    }
                };
                match doctor_service::update_doctor(
                    storage,
                    doctor_id,
                    name,
                    specialization,
                    consultation_fee,
                    availability,
                ) {
                    Ok(()) => println!("Doctor updated successfully."),
                    Err(e) => println!("Error: {e}"),
                }
            }
            "6" => {
                let doctor_id = match read_u32("Doctor ID: ") {
                    Ok(v) => v,
                    Err(e) => {
                        println!("Error: {e}");
                        continue;
                    }
                };
                let availability = match read_bool("Set availability (yes/no): ") {
                    Ok(v) => v,
                    Err(e) => {
                        println!("Error: {e}");
                        continue;
                    }
                };
                match doctor_service::change_doctor_availability(storage, doctor_id, availability) {
                    Ok(()) => println!("Doctor availability updated."),
                    Err(e) => println!("Error: {e}"),
                }
            }
            "0" => break,
            _ => println!("Invalid selection. Please try again."),
        }
    }
}

fn handle_appointment_menu(storage: &mut HospitalStorage) {
    loop {
        println!();
        println!("--- Appointment Management ---");
        println!("1. Book an appointment");
        println!("2. View all appointments");
        println!("3. Search / history by patient ID");
        println!("4. Search / history by doctor ID");
        println!("5. Reschedule an appointment");
        println!("6. Cancel an appointment");
        println!("7. Complete an appointment");
        println!("8. View appointments sorted by date and time");
        println!("0. Back to main menu");

        match read_line("Select option: ").as_str() {
            "1" => {
                let appointment_id = match read_u32("Appointment ID: ") {
                    Ok(v) => v,
                    Err(e) => {
                        println!("Error: {e}");
                        continue;
                    }
                };
                let patient_id = match read_u32("Patient ID: ") {
                    Ok(v) => v,
                    Err(e) => {
                        println!("Error: {e}");
                        continue;
                    }
                };
                let doctor_id = match read_u32("Doctor ID: ") {
                    Ok(v) => v,
                    Err(e) => {
                        println!("Error: {e}");
                        continue;
                    }
                };
                let appointment_date = read_line("Appointment Date (YYYY-MM-DD): ");
                let appointment_time = read_line("Appointment Time (HH:MM): ");
                let appointment = Appointment::new(
                    appointment_id,
                    patient_id,
                    doctor_id,
                    appointment_date,
                    appointment_time,
                );
                match appointment_service::book_appointment(storage, appointment) {
                    Ok(()) => println!("Appointment booked successfully."),
                    Err(e) => println!("Error: {e}"),
                }
            }
            "2" => {
                let billables = appointment_service::get_billable_appointments(storage);
                if billables.is_empty() {
                    println!("No appointments found.");
                } else {
                    for item in billables {
                        item.display_info();
                    }
                }
            }
            "3" => {
                let patient_id = match read_u32("Enter Patient ID: ") {
                    Ok(v) => v,
                    Err(e) => {
                        println!("Error: {e}");
                        continue;
                    }
                };
                let results =
                    appointment_service::search_appointments_by_patient(storage, patient_id);
                if results.is_empty() {
                    println!("No appointments found for patient ID {patient_id}.");
                } else {
                    for appt in results {
                        appt.display_info();
                    }
                }
            }
            "4" => {
                let doctor_id = match read_u32("Enter Doctor ID: ") {
                    Ok(v) => v,
                    Err(e) => {
                        println!("Error: {e}");
                        continue;
                    }
                };
                let results =
                    appointment_service::search_appointments_by_doctor(storage, doctor_id);
                if results.is_empty() {
                    println!("No appointments found for doctor ID {doctor_id}.");
                } else {
                    for appt in results {
                        appt.display_info();
                    }
                }
            }
            "5" => {
                let appointment_id = match read_u32("Appointment ID to reschedule: ") {
                    Ok(v) => v,
                    Err(e) => {
                        println!("Error: {e}");
                        continue;
                    }
                };
                let new_date = read_line("New Date (YYYY-MM-DD): ");
                let new_time = read_line("New Time (HH:MM): ");
                match appointment_service::reschedule_appointment(
                    storage,
                    appointment_id,
                    new_date,
                    new_time,
                ) {
                    Ok(()) => println!("Appointment rescheduled successfully."),
                    Err(e) => println!("Error: {e}"),
                }
            }
            "6" => {
                let appointment_id = match read_u32("Appointment ID to cancel: ") {
                    Ok(v) => v,
                    Err(e) => {
                        println!("Error: {e}");
                        continue;
                    }
                };
                match appointment_service::cancel_appointment(storage, appointment_id) {
                    Ok(()) => println!("Appointment cancelled successfully."),
                    Err(e) => println!("Error: {e}"),
                }
            }
            "7" => {
                let appointment_id = match read_u32("Appointment ID to complete: ") {
                    Ok(v) => v,
                    Err(e) => {
                        println!("Error: {e}");
                        continue;
                    }
                };
                match appointment_service::complete_appointment(storage, appointment_id) {
                    Ok(()) => println!("Appointment marked as completed."),
                    Err(e) => println!("Error: {e}"),
                }
            }
            "8" => {
                let sorted = appointment_service::get_appointments_sorted_by_datetime(storage);
                if sorted.is_empty() {
                    println!("No appointments found.");
                } else {
                    for appt in sorted {
                        appt.display_info();
                    }
                }
            }
            "0" => break,
            _ => println!("Invalid selection. Please try again."),
        }
    }
}

fn handle_reports_menu(storage: &HospitalStorage) {
    loop {
        println!();
        println!("--- Operational Reports ---");
        println!("1. Completed & cancelled appointments summary");
        println!("2. Total revenue from completed appointments");
        println!("3. Daily appointment report");
        println!("4. Doctor-wise appointment statistics");
        println!("0. Back to main menu");

        match read_line("Select option: ").as_str() {
            "1" => {
                let completed_count = appointment_service::count_completed_appointments(storage);
                let cancelled = appointment_service::get_cancelled_appointments(storage);
                let combined =
                    appointment_service::get_completed_and_cancelled_appointments(storage);

                println!("Completed appointments count: {completed_count}");
                println!("Cancelled appointments ({}):", cancelled.len());
                if cancelled.is_empty() {
                    println!("None");
                } else {
                    for appt in cancelled {
                        appt.display_info();
                    }
                }
                println!(
                    "All completed and cancelled appointments ({}):",
                    combined.len()
                );
                if combined.is_empty() {
                    println!("None");
                } else {
                    for appt in combined {
                        appt.display_info();
                    }
                }
            }
            "2" => {
                let revenue = appointment_service::calculate_total_completed_revenue(storage);
                let completed_count = appointment_service::count_completed_appointments(storage);
                println!("Completed appointments: {completed_count}");
                println!("Total consultation revenue: {revenue:.2}");
            }
            "3" => {
                let date = read_line("Enter Date (YYYY-MM-DD): ");
                let report = appointment_service::get_daily_appointment_report(storage, &date);
                if report.is_empty() {
                    println!("No appointments scheduled on {date}.");
                } else {
                    println!("Appointments on {date} ({}):", report.len());
                    for appt in report {
                        appt.display_info();
                    }
                }
            }
            "4" => {
                let stats = appointment_service::get_doctor_appointment_stats(storage);
                if stats.is_empty() {
                    println!("No doctors registered.");
                } else {
                    for entry in stats {
                        println!(
                            "Doctor [ID: {}] {} ({}) | Total: {} | Scheduled: {} | Completed: {} | Cancelled: {} | Revenue: {:.2}",
                            entry.doctor_id,
                            entry.doctor_name,
                            entry.specialization,
                            entry.total_appointments,
                            entry.scheduled_count,
                            entry.completed_count,
                            entry.cancelled_count,
                            entry.completed_revenue
                        );
                    }
                }
            }
            "0" => break,
            _ => println!("Invalid selection. Please try again."),
        }
    }
}

fn main() {
    let mut storage = HospitalStorage::new();

    loop {
        print_main_menu();
        match read_line("Select option: ").as_str() {
            "1" => handle_patient_menu(&mut storage),
            "2" => handle_doctor_menu(&mut storage),
            "3" => handle_appointment_menu(&mut storage),
            "4" => handle_reports_menu(&storage),
            "0" => {
                println!("Exiting Hospital Appointment & Patient Management System.");
                break;
            }
            _ => println!("Invalid selection. Please try again."),
        }
    }
}
