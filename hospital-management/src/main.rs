use std::env;
use std::io::{self, Write};

use hospital_management::models::{Appointment, Doctor, Gender, Patient};
use hospital_management::services::{AppointmentService, DoctorService, PatientService};
use hospital_management::storage::HospitalStorage;
use hospital_management::traits::DisplayInfo;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.iter().any(|a| a == "--demo") {
        run_practical_exam_demo();
        return;
    }

    let mut storage = HospitalStorage::new();
    println!("====================================================");
    println!(" Hospital Appointment & Patient Management System");
    println!("====================================================");

    loop {
        println!("\nMain Menu:");
        println!("  1. Patient Management");
        println!("  2. Doctor Management");
        println!("  3. Appointment Management");
        println!("  4. Operational Reports");
        println!("  5. Run Practical Examination Demo (Section 11)");
        println!("  0. Exit");

        let Some(choice) = read_line_prompt("Select an option: ") else {
            println!("\nInput closed. Exiting.");
            break;
        };

        match choice.as_str() {
            "1" => handle_patient_menu(&mut storage),
            "2" => handle_doctor_menu(&mut storage),
            "3" => handle_appointment_menu(&mut storage),
            "4" => handle_reports_menu(&storage),
            "5" => run_practical_exam_demo(),
            "0" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid selection. Please choose 0-5."),
        }
    }
}

fn read_line_prompt(prompt: &str) -> Option<String> {
    print!("{prompt}");
    if io::stdout().flush().is_err() {
        return None;
    }
    let mut input = String::new();
    match io::stdin().read_line(&mut input) {
        Ok(0) => None,
        Ok(_) => Some(input.trim().to_string()),
        Err(_) => None,
    }
}

fn read_u32(prompt: &str) -> Option<u32> {
    loop {
        let raw = read_line_prompt(prompt)?;
        match raw.parse::<u32>() {
            Ok(val) => return Some(val),
            Err(_) => println!("Invalid number. Please enter a positive integer."),
        }
    }
}

fn read_u8(prompt: &str) -> Option<u8> {
    loop {
        let raw = read_line_prompt(prompt)?;
        match raw.parse::<u8>() {
            Ok(val) => return Some(val),
            Err(_) => println!("Invalid age. Please enter an integer between 1 and 130."),
        }
    }
}

fn read_f64(prompt: &str) -> Option<f64> {
    loop {
        let raw = read_line_prompt(prompt)?;
        match raw.parse::<f64>() {
            Ok(val) => return Some(val),
            Err(_) => println!("Invalid amount. Please enter a valid decimal number."),
        }
    }
}

fn read_bool(prompt: &str) -> Option<bool> {
    loop {
        let raw = read_line_prompt(prompt)?;
        match raw.to_lowercase().as_str() {
            "true" | "yes" | "y" | "1" => return Some(true),
            "false" | "no" | "n" | "0" => return Some(false),
            _ => println!("Please enter 'yes'/'no' or 'true'/'false'."),
        }
    }
}

fn read_gender(prompt: &str) -> Option<Gender> {
    loop {
        let raw = read_line_prompt(prompt)?;
        match raw.to_lowercase().as_str() {
            "male" | "m" => return Some(Gender::Male),
            "female" | "f" => return Some(Gender::Female),
            "other" | "o" => return Some(Gender::Other),
            _ => println!("Invalid gender. Enter Male, Female, or Other."),
        }
    }
}

fn read_optional_string(prompt: &str) -> Option<Option<String>> {
    let raw = read_line_prompt(prompt)?;
    if raw.is_empty() {
        Some(None)
    } else {
        Some(Some(raw))
    }
}

fn handle_patient_menu(storage: &mut HospitalStorage) {
    loop {
        println!("\n--- Patient Management ---");
        println!("  1. Register a new patient");
        println!("  2. Display all patients");
        println!("  3. Search patient by ID");
        println!("  4. Search patients by name");
        println!("  5. Update patient details");
        println!("  6. Deactivate a patient");
        println!("  7. Display active and inactive patients");
        println!("  8. Display all active patients");
        println!("  9. Display patients sorted by name");
        println!("  0. Back");

        let Some(choice) = read_line_prompt("Select an option: ") else {
            return;
        };

        match choice.as_str() {
            "1" => {
                let Some(id) = read_u32("Patient ID: ") else { return };
                let Some(name) = read_line_prompt("Name: ") else { return };
                let Some(age) = read_u8("Age: ") else { return };
                let Some(phone) = read_line_prompt("Phone: ") else { return };
                let Some(gender) = read_gender("Gender (Male/Female/Other): ") else { return };

                let patient = Patient::new(id, name, age, phone, gender);
                match PatientService::register_patient(storage, patient) {
                    Ok(()) => println!("Patient registered successfully."),
                    Err(e) => println!("Error: {e}"),
                }
            }
            "2" => PatientService::display_all_patients(storage),
            "3" => {
                let Some(id) = read_u32("Enter Patient ID: ") else { return };
                match PatientService::find_patient_by_id(storage, id) {
                    Some(p) => p.display_info(),
                    None => println!("No patient found with ID {id}."),
                }
            }
            "4" => {
                let Some(query) = read_line_prompt("Enter name query: ") else { return };
                let matches = PatientService::search_patients_by_name(storage, &query);
                if matches.is_empty() {
                    println!("No patients matched '{query}'.");
                } else {
                    for p in matches {
                        p.display_info();
                    }
                }
            }
            "5" => {
                let Some(id) = read_u32("Patient ID to update: ") else { return };
                println!("Leave blank to keep existing value.");
                let Some(name) = read_optional_string("New Name: ") else { return };
                let Some(age_raw) = read_optional_string("New Age: ") else { return };
                let age = match age_raw {
                    Some(s) => match s.parse::<u8>() {
                        Ok(v) => Some(v),
                        Err(_) => {
                            println!("Error: Invalid age value.");
                            continue;
                        }
                    },
                    None => None,
                };
                let Some(phone) = read_optional_string("New Phone: ") else { return };
                let Some(gender_raw) = read_optional_string("New Gender (Male/Female/Other): ") else {
                    return;
                };
                let gender = match gender_raw {
                    Some(s) => match s.to_lowercase().as_str() {
                        "male" | "m" => Some(Gender::Male),
                        "female" | "f" => Some(Gender::Female),
                        "other" | "o" => Some(Gender::Other),
                        _ => {
                            println!("Error: Invalid gender value.");
                            continue;
                        }
                    },
                    None => None,
                };

                match PatientService::update_patient(storage, id, name, age, phone, gender) {
                    Ok(()) => println!("Patient updated successfully."),
                    Err(e) => println!("Error: {e}"),
                }
            }
            "6" => {
                let Some(id) = read_u32("Patient ID to deactivate: ") else { return };
                match PatientService::deactivate_patient(storage, id) {
                    Ok(()) => println!("Patient {id} deactivated."),
                    Err(e) => println!("Error: {e}"),
                }
            }
            "7" => PatientService::display_active_and_inactive_patients(storage),
            "8" => PatientService::display_active_patients(storage),
            "9" => {
                let sorted = PatientService::list_patients_sorted_by_name(storage);
                if sorted.is_empty() {
                    println!("No patients registered.");
                } else {
                    println!("\n--- Patients Sorted by Name ---");
                    for p in sorted {
                        p.display_info();
                    }
                }
            }
            "0" => return,
            _ => println!("Invalid selection."),
        }
    }
}

fn handle_doctor_menu(storage: &mut HospitalStorage) {
    loop {
        println!("\n--- Doctor Management ---");
        println!("  1. Add a doctor");
        println!("  2. Display all doctors");
        println!("  3. Search doctor by ID");
        println!("  4. Search / display doctors by specialization");
        println!("  5. Update doctor information");
        println!("  6. Change doctor availability");
        println!("  0. Back");

        let Some(choice) = read_line_prompt("Select an option: ") else {
            return;
        };

        match choice.as_str() {
            "1" => {
                let Some(id) = read_u32("Doctor ID: ") else { return };
                let Some(name) = read_line_prompt("Name: ") else { return };
                let Some(spec) = read_line_prompt("Specialization: ") else { return };
                let Some(fee) = read_f64("Consultation Fee: ") else { return };
                let Some(avail) = read_bool("Available (yes/no): ") else { return };

                let doctor = Doctor::new(id, name, spec, fee, avail);
                match DoctorService::add_doctor(storage, doctor) {
                    Ok(()) => println!("Doctor added successfully."),
                    Err(e) => println!("Error: {e}"),
                }
            }
            "2" => DoctorService::display_all_doctors(storage),
            "3" => {
                let Some(id) = read_u32("Enter Doctor ID: ") else { return };
                match DoctorService::find_doctor_by_id(storage, id) {
                    Some(d) => d.display_info(),
                    None => println!("No doctor found with ID {id}."),
                }
            }
            "4" => {
                let Some(spec) = read_line_prompt("Enter specialization: ") else { return };
                DoctorService::display_doctors_by_specialization(storage, &spec);
            }
            "5" => {
                let Some(id) = read_u32("Doctor ID to update: ") else { return };
                println!("Leave blank to keep existing value.");
                let Some(name) = read_optional_string("New Name: ") else { return };
                let Some(spec) = read_optional_string("New Specialization: ") else { return };
                let Some(fee_raw) = read_optional_string("New Consultation Fee: ") else { return };
                let fee = match fee_raw {
                    Some(s) => match s.parse::<f64>() {
                        Ok(v) => Some(v),
                        Err(_) => {
                            println!("Error: Invalid fee value.");
                            continue;
                        }
                    },
                    None => None,
                };

                match DoctorService::update_doctor(storage, id, name, spec, fee) {
                    Ok(()) => println!("Doctor updated successfully."),
                    Err(e) => println!("Error: {e}"),
                }
            }
            "6" => {
                let Some(id) = read_u32("Doctor ID: ") else { return };
                let Some(avail) = read_bool("Set available? (yes/no): ") else { return };
                match DoctorService::change_doctor_availability(storage, id, avail) {
                    Ok(()) => println!("Doctor availability updated."),
                    Err(e) => println!("Error: {e}"),
                }
            }
            "0" => return,
            _ => println!("Invalid selection."),
        }
    }
}

fn handle_appointment_menu(storage: &mut HospitalStorage) {
    loop {
        println!("\n--- Appointment Management ---");
        println!("  1. Book an appointment");
        println!("  2. View all appointments");
        println!("  3. Search appointments by Patient ID");
        println!("  4. Search appointments by Doctor ID");
        println!("  5. Reschedule an appointment");
        println!("  6. Cancel an appointment");
        println!("  7. Complete an appointment");
        println!("  8. Display appointment history (Patient or Doctor)");
        println!("  9. View all appointments sorted by date & time");
        println!("  0. Back");

        let Some(choice) = read_line_prompt("Select an option: ") else {
            return;
        };

        match choice.as_str() {
            "1" => {
                let Some(appt_id) = read_u32("Appointment ID: ") else { return };
                let Some(patient_id) = read_u32("Patient ID: ") else { return };
                let Some(doctor_id) = read_u32("Doctor ID: ") else { return };
                let Some(date) = read_line_prompt("Appointment Date (YYYY-MM-DD): ") else {
                    return;
                };
                let Some(time) = read_line_prompt("Appointment Time (HH:MM): ") else { return };

                let appt = Appointment::new(appt_id, patient_id, doctor_id, date, time);
                match AppointmentService::book_appointment(storage, appt) {
                    Ok(()) => println!("Appointment booked successfully."),
                    Err(e) => println!("Error: {e}"),
                }
            }
            "2" => AppointmentService::view_all_appointments(storage),
            "3" => {
                let Some(pid) = read_u32("Enter Patient ID: ") else { return };
                let results = AppointmentService::search_by_patient_id(storage, pid);
                if results.is_empty() {
                    println!("No appointments found for Patient ID {pid}.");
                } else {
                    for appt in results {
                        appt.display_info();
                    }
                }
            }
            "4" => {
                let Some(did) = read_u32("Enter Doctor ID: ") else { return };
                let results = AppointmentService::search_by_doctor_id(storage, did);
                if results.is_empty() {
                    println!("No appointments found for Doctor ID {did}.");
                } else {
                    for appt in results {
                        appt.display_info();
                    }
                }
            }
            "5" => {
                let Some(appt_id) = read_u32("Appointment ID to reschedule: ") else { return };
                let Some(new_date) = read_line_prompt("New Date (YYYY-MM-DD): ") else { return };
                let Some(new_time) = read_line_prompt("New Time (HH:MM): ") else { return };
                match AppointmentService::reschedule_appointment(
                    storage, appt_id, new_date, new_time,
                ) {
                    Ok(()) => println!("Appointment rescheduled successfully."),
                    Err(e) => println!("Error: {e}"),
                }
            }
            "6" => {
                let Some(appt_id) = read_u32("Appointment ID to cancel: ") else { return };
                match AppointmentService::cancel_appointment(storage, appt_id) {
                    Ok(()) => println!("Appointment cancelled."),
                    Err(e) => println!("Error: {e}"),
                }
            }
            "7" => {
                let Some(appt_id) = read_u32("Appointment ID to complete: ") else { return };
                match AppointmentService::complete_appointment(storage, appt_id) {
                    Ok(()) => println!("Appointment completed."),
                    Err(e) => println!("Error: {e}"),
                }
            }
            "8" => {
                let Some(kind) =
                    read_line_prompt("View history for (P)atient or (D)octor? ")
                else {
                    return;
                };
                match kind.to_lowercase().as_str() {
                    "p" | "patient" => {
                        let Some(pid) = read_u32("Patient ID: ") else { return };
                        match AppointmentService::patient_appointment_history(storage, pid) {
                            Ok(history) if history.is_empty() => {
                                println!("No appointment history for Patient ID {pid}.")
                            }
                            Ok(history) => {
                                println!("\n--- Patient {pid} Appointment History ---");
                                for appt in history {
                                    appt.display_info();
                                }
                            }
                            Err(e) => println!("Error: {e}"),
                        }
                    }
                    "d" | "doctor" => {
                        let Some(did) = read_u32("Doctor ID: ") else { return };
                        match AppointmentService::doctor_appointment_history(storage, did) {
                            Ok(history) if history.is_empty() => {
                                println!("No appointment history for Doctor ID {did}.")
                            }
                            Ok(history) => {
                                println!("\n--- Doctor {did} Appointment History ---");
                                for appt in history {
                                    appt.display_info();
                                }
                            }
                            Err(e) => println!("Error: {e}"),
                        }
                    }
                    _ => println!("Please enter P or D."),
                }
            }
            "9" => {
                let sorted = AppointmentService::list_appointments_sorted(storage);
                if sorted.is_empty() {
                    println!("No appointments found.");
                } else {
                    println!("\n--- Appointments Sorted by Date & Time ---");
                    for appt in sorted {
                        appt.display_info();
                    }
                }
            }
            "0" => return,
            _ => println!("Invalid selection."),
        }
    }
}

fn handle_reports_menu(storage: &HospitalStorage) {
    let Some(date_opt) = read_optional_string(
        "Enter date (YYYY-MM-DD) for daily report (or leave blank to skip): ",
    ) else {
        return;
    };
    AppointmentService::display_operational_reports(storage, date_opt.as_deref());
}

/// Runs the 8-step Practical Examination Scenario from Section 11 of the specification.
fn run_practical_exam_demo() {
    println!("\n============================================================");
    println!(" Running Section 11 Practical Examination Scenario");
    println!("============================================================");

    let mut demo_storage = HospitalStorage::new();

    // Step 1: Register two patients.
    println!("\n[Step 1] Registering two patients...");
    let p1 = Patient::new(
        1,
        "Aarav Sharma".to_string(),
        32,
        "9876543210".to_string(),
        Gender::Male,
    );
    let p2 = Patient::new(
        2,
        "Meera Nair".to_string(),
        27,
        "9876501234".to_string(),
        Gender::Female,
    );
    for p in [p1, p2] {
        match PatientService::register_patient(&mut demo_storage, p) {
            Ok(()) => println!("  Registered patient successfully."),
            Err(e) => println!("  Failed: {e}"),
        }
    }
    PatientService::display_all_patients(&demo_storage);

    // Step 2: Add two doctors with different specializations.
    println!("\n[Step 2] Adding two doctors with different specializations...");
    let d1 = Doctor::new(
        101,
        "Vikram Rao".to_string(),
        "Cardiology".to_string(),
        800.0,
        true,
    );
    let d2 = Doctor::new(
        102,
        "Ananya Iyer".to_string(),
        "Dermatology".to_string(),
        600.0,
        true,
    );
    for d in [d1, d2] {
        match DoctorService::add_doctor(&mut demo_storage, d) {
            Ok(()) => println!("  Added doctor successfully."),
            Err(e) => println!("  Failed: {e}"),
        }
    }
    DoctorService::display_all_doctors(&demo_storage);

    // Step 3: Book an appointment for a patient with a doctor.
    println!("\n[Step 3] Booking Appointment 1001 for Patient 1 with Dr. 101 (2026-12-15 10:00)...");
    let a1 = Appointment::new(
        1001,
        1,
        101,
        "2026-12-15".to_string(),
        "10:00".to_string(),
    );
    match AppointmentService::book_appointment(&mut demo_storage, a1) {
        Ok(()) => println!("  Appointment 1001 booked."),
        Err(e) => println!("  Error: {e}"),
    }

    // Step 4: Cancel the first appointment.
    println!("\n[Step 4] Cancelling Appointment 1001...");
    match AppointmentService::cancel_appointment(&mut demo_storage, 1001) {
        Ok(()) => println!("  Appointment 1001 cancelled; doctor's slot released."),
        Err(e) => println!("  Error: {e}"),
    }

    // Step 5: Book another appointment in the same doctor's released time slot.
    println!(
        "\n[Step 5] Booking Appointment 1002 in Dr. 101's released slot (2026-12-15 10:00)..."
    );
    let a2 = Appointment::new(
        1002,
        2,
        101,
        "2026-12-15".to_string(),
        "10:00".to_string(),
    );
    match AppointmentService::book_appointment(&mut demo_storage, a2) {
        Ok(()) => println!("  Appointment 1002 booked successfully in the released slot."),
        Err(e) => println!("  Error: {e}"),
    }

    // Step 6: Attempt to book two appointments for the same doctor at the same date and time.
    println!(
        "\n[Step 6] Attempting double-booking Appointment 1003 for Dr. 101 at 2026-12-15 10:00..."
    );
    let a3 = Appointment::new(
        1003,
        1,
        101,
        "2026-12-15".to_string(),
        "10:00".to_string(),
    );
    match AppointmentService::book_appointment(&mut demo_storage, a3) {
        Ok(()) => println!("  Unexpectedly succeeded."),
        Err(e) => println!("  Correctly rejected: {e}"),
    }

    // Step 7: Complete an appointment and demonstrate a completed appointment cannot be cancelled.
    println!("\n[Step 7] Completing Appointment 1002, then attempting to cancel it...");
    match AppointmentService::complete_appointment(&mut demo_storage, 1002) {
        Ok(()) => println!("  Appointment 1002 marked Completed."),
        Err(e) => println!("  Error: {e}"),
    }
    match AppointmentService::cancel_appointment(&mut demo_storage, 1002) {
        Ok(()) => println!("  Unexpectedly cancelled."),
        Err(e) => println!("  Correctly rejected: {e}"),
    }

    // Step 8: Generate report showing completed and cancelled appointments.
    println!("\n[Step 8] Generating operational reports...");
    AppointmentService::display_operational_reports(&demo_storage, Some("2026-12-15"));
}
