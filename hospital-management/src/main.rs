use std::io::{self, Write};

use hospital_management::{
    Appointment, BillableAppointment, Calculable, DisplayInfo, Doctor, Gender, HospitalStorage,
    Patient,
};

const DEFAULT_STORAGE_PATH: &str = "hospital_data.json";

fn main() {
    let mut storage = HospitalStorage::new();
    println!("============================================================");
    println!("   Hospital Appointment & Patient Management System (Rust)  ");
    println!("============================================================");

    loop {
        println!("\n--- Main Menu ---");
        println!("1. Patient Management");
        println!("2. Doctor Management");
        println!("3. Appointment Management");
        println!("4. Reports & Analytics");
        println!("5. Save / Load Data (JSON)");
        println!("0. Exit");

        let Some(choice) = read_line_trimmed("Select an option: ") else {
            println!("\nExiting system. Goodbye!");
            break;
        };

        match choice.as_str() {
            "1" => patient_menu(&mut storage),
            "2" => doctor_menu(&mut storage),
            "3" => appointment_menu(&mut storage),
            "4" => reports_menu(&storage),
            "5" => storage_menu(&mut storage),
            "0" => {
                println!("Exiting Hospital Management System. Goodbye!");
                break;
            }
            _ => println!("[ERROR] Invalid option '{}'. Please enter 0-5.", choice),
        }
    }
}

fn patient_menu(storage: &mut HospitalStorage) {
    loop {
        println!("\n--- Patient Management ---");
        println!("1. Register a new patient");
        println!("2. Display all patients");
        println!("3. Search patient by ID");
        println!("4. Search patients by name");
        println!("5. Update patient details");
        println!("6. Deactivate a patient");
        println!("7. Activate a patient");
        println!("8. Display active and inactive patients");
        println!("9. Display all active patients");
        println!("10. Display patients sorted by name");
        println!("0. Back to Main Menu");

        let Some(choice) = read_line_trimmed("Select an option: ") else {
            return;
        };

        match choice.as_str() {
            "1" => {
                let Some(id) = read_u32("Patient ID (positive integer): ") else {
                    continue;
                };
                let Some(name) = read_non_empty("Name: ") else {
                    continue;
                };
                let Some(age) = read_u8("Age (1-130): ") else {
                    continue;
                };
                let Some(phone) = read_non_empty("Phone: ") else {
                    continue;
                };
                let Some(gender) = read_gender("Gender (Male/Female/Other): ") else {
                    continue;
                };

                let patient = Patient::new(id, name, age, phone, gender);
                match storage.patients.register_patient(patient) {
                    Ok(()) => println!("[OK] Patient registered successfully."),
                    Err(e) => println!("[ERROR] {}", e),
                }
            }
            "2" => storage.patients.display_all_patients(),
            "3" => {
                let Some(id) = read_u32("Enter Patient ID: ") else {
                    continue;
                };
                match storage.patients.find_by_id(id) {
                    Some(patient) => patient.display_info(),
                    None => println!("[INFO] No patient found with ID {}.", id),
                }
            }
            "4" => {
                let Some(query) = read_non_empty("Enter name or partial name: ") else {
                    continue;
                };
                let matches = storage.patients.search_by_name(&query);
                if matches.is_empty() {
                    println!("[INFO] No patients matching '{}'.", query);
                } else {
                    println!("\n--- Search Results ({}) ---", matches.len());
                    for patient in matches {
                        patient.display_info();
                    }
                }
            }
            "5" => {
                let Some(id) = read_u32("Enter Patient ID to update: ") else {
                    continue;
                };
                let Some(name) = read_optional_string("New Name (leave blank to keep current): ")
                else {
                    continue;
                };
                let Some(age) = read_optional_u8("New Age (leave blank to keep current): ") else {
                    continue;
                };
                let Some(phone) = read_optional_string("New Phone (leave blank to keep current): ")
                else {
                    continue;
                };
                let Some(gender) = read_optional_gender(
                    "New Gender Male/Female/Other (leave blank to keep current): ",
                ) else {
                    continue;
                };

                match storage
                    .patients
                    .update_patient(id, name, age, phone, gender)
                {
                    Ok(()) => println!("[OK] Patient details updated successfully."),
                    Err(e) => println!("[ERROR] {}", e),
                }
            }
            "6" => {
                let Some(id) = read_u32("Enter Patient ID to deactivate: ") else {
                    continue;
                };
                match storage.patients.deactivate_patient(id) {
                    Ok(()) => println!("[OK] Patient {} deactivated.", id),
                    Err(e) => println!("[ERROR] {}", e),
                }
            }
            "7" => {
                let Some(id) = read_u32("Enter Patient ID to activate: ") else {
                    continue;
                };
                match storage.patients.activate_patient(id) {
                    Ok(()) => println!("[OK] Patient {} activated.", id),
                    Err(e) => println!("[ERROR] {}", e),
                }
            }
            "8" => storage.patients.display_active_and_inactive_patients(),
            "9" => storage.patients.display_active_patients(),
            "10" => {
                let sorted = storage.patients.get_patients_sorted_by_name();
                if sorted.is_empty() {
                    println!("No patients registered.");
                } else {
                    println!("\n--- Patients Sorted by Name ({}) ---", sorted.len());
                    for p in sorted {
                        p.display_info();
                    }
                }
            }
            "0" => return,
            _ => println!("[ERROR] Invalid option '{}'.", choice),
        }
    }
}

fn doctor_menu(storage: &mut HospitalStorage) {
    loop {
        println!("\n--- Doctor Management ---");
        println!("1. Add a doctor");
        println!("2. Display all doctors");
        println!("3. Search doctor by ID");
        println!("4. Display doctors by specialization");
        println!("5. Update doctor information");
        println!("6. Change doctor availability");
        println!("0. Back to Main Menu");

        let Some(choice) = read_line_trimmed("Select an option: ") else {
            return;
        };

        match choice.as_str() {
            "1" => {
                let Some(id) = read_u32("Doctor ID (positive integer): ") else {
                    continue;
                };
                let Some(name) = read_non_empty("Name: ") else {
                    continue;
                };
                let Some(spec) = read_non_empty("Specialization: ") else {
                    continue;
                };
                let Some(fee) = read_f64("Consultation Fee: ") else {
                    continue;
                };
                let Some(avail) = read_bool("Available? (yes/no): ") else {
                    continue;
                };

                let doctor = Doctor::new(id, name, spec, fee, avail);
                match storage.doctors.add_doctor(doctor) {
                    Ok(()) => println!("[OK] Doctor added successfully."),
                    Err(e) => println!("[ERROR] {}", e),
                }
            }
            "2" => storage.doctors.display_all_doctors(),
            "3" => {
                let Some(id) = read_u32("Enter Doctor ID: ") else {
                    continue;
                };
                match storage.doctors.find_by_id(id) {
                    Some(doctor) => doctor.display_info(),
                    None => println!("[INFO] No doctor found with ID {}.", id),
                }
            }
            "4" => {
                let Some(spec) = read_non_empty("Enter specialization: ") else {
                    continue;
                };
                storage.doctors.display_doctors_by_specialization(&spec);
            }
            "5" => {
                let Some(id) = read_u32("Enter Doctor ID to update: ") else {
                    continue;
                };
                let Some(name) = read_optional_string("New Name (leave blank to keep current): ")
                else {
                    continue;
                };
                let Some(spec) =
                    read_optional_string("New Specialization (leave blank to keep current): ")
                else {
                    continue;
                };
                let Some(fee) =
                    read_optional_f64("New Consultation Fee (leave blank to keep current): ")
                else {
                    continue;
                };

                match storage.doctors.update_doctor(id, name, spec, fee) {
                    Ok(()) => println!("[OK] Doctor details updated successfully."),
                    Err(e) => println!("[ERROR] {}", e),
                }
            }
            "6" => {
                let Some(id) = read_u32("Enter Doctor ID: ") else {
                    continue;
                };
                let Some(avail) = read_bool("Set Available? (yes/no): ") else {
                    continue;
                };
                match storage.doctors.set_availability(id, avail) {
                    Ok(()) => println!("[OK] Doctor {} availability updated.", id),
                    Err(e) => println!("[ERROR] {}", e),
                }
            }
            "0" => return,
            _ => println!("[ERROR] Invalid option '{}'.", choice),
        }
    }
}

fn appointment_menu(storage: &mut HospitalStorage) {
    loop {
        println!("\n--- Appointment Management ---");
        println!("1. Book an appointment");
        println!("2. View all appointments");
        println!("3. Search appointments by Patient ID");
        println!("4. Search appointments by Doctor ID");
        println!("5. Reschedule an appointment");
        println!("6. Cancel an appointment");
        println!("7. Complete an appointment");
        println!("8. Display appointment history for a Patient");
        println!("9. Display appointment history for a Doctor");
        println!("10. View appointments sorted by date & time");
        println!("0. Back to Main Menu");

        let Some(choice) = read_line_trimmed("Select an option: ") else {
            return;
        };

        match choice.as_str() {
            "1" => {
                let Some(appt_id) = read_u32("Appointment ID (positive integer): ") else {
                    continue;
                };
                let Some(patient_id) = read_u32("Patient ID: ") else {
                    continue;
                };
                let Some(doctor_id) = read_u32("Doctor ID: ") else {
                    continue;
                };
                let Some(date) = read_non_empty("Appointment Date (YYYY-MM-DD): ") else {
                    continue;
                };
                let Some(time) = read_non_empty("Appointment Time (HH:MM, 24h): ") else {
                    continue;
                };

                let appt = Appointment::new(appt_id, patient_id, doctor_id, date, time);
                match storage.appointments.book_appointment(
                    appt.clone(),
                    &storage.patients,
                    &storage.doctors,
                ) {
                    Ok(()) => {
                        if let Some(doc) = storage.doctors.find_by_id(doctor_id) {
                            let fee = BillableAppointment {
                                appointment: &appt,
                                doctor: doc,
                            }
                            .calculate_fee();
                            println!(
                                "[OK] Appointment {} booked successfully. Consultation Fee: ${:.2}",
                                appt_id, fee
                            );
                        } else {
                            println!("[OK] Appointment {} booked successfully.", appt_id);
                        }
                    }
                    Err(e) => println!("[ERROR] {}", e),
                }
            }
            "2" => storage.appointments.display_all_appointments(),
            "3" => {
                let Some(patient_id) = read_u32("Enter Patient ID: ") else {
                    continue;
                };
                let results = storage.appointments.search_by_patient_id(patient_id);
                if results.is_empty() {
                    println!("[INFO] No appointments found for Patient ID {}.", patient_id);
                } else {
                    println!("\n--- Appointments for Patient {} ({}) ---", patient_id, results.len());
                    for a in results {
                        a.display_info();
                    }
                }
            }
            "4" => {
                let Some(doctor_id) = read_u32("Enter Doctor ID: ") else {
                    continue;
                };
                let results = storage.appointments.search_by_doctor_id(doctor_id);
                if results.is_empty() {
                    println!("[INFO] No appointments found for Doctor ID {}.", doctor_id);
                } else {
                    println!("\n--- Appointments for Doctor {} ({}) ---", doctor_id, results.len());
                    for a in results {
                        a.display_info();
                    }
                }
            }
            "5" => {
                let Some(appt_id) = read_u32("Enter Appointment ID to reschedule: ") else {
                    continue;
                };
                let Some(new_date) = read_non_empty("New Date (YYYY-MM-DD): ") else {
                    continue;
                };
                let Some(new_time) = read_non_empty("New Time (HH:MM, 24h): ") else {
                    continue;
                };
                match storage.appointments.reschedule_appointment(
                    appt_id,
                    new_date,
                    new_time,
                    &storage.doctors,
                ) {
                    Ok(()) => println!("[OK] Appointment {} rescheduled successfully.", appt_id),
                    Err(e) => println!("[ERROR] {}", e),
                }
            }
            "6" => {
                let Some(appt_id) = read_u32("Enter Appointment ID to cancel: ") else {
                    continue;
                };
                match storage.appointments.cancel_appointment(appt_id) {
                    Ok(()) => println!("[OK] Appointment {} cancelled.", appt_id),
                    Err(e) => println!("[ERROR] {}", e),
                }
            }
            "7" => {
                let Some(appt_id) = read_u32("Enter Appointment ID to complete: ") else {
                    continue;
                };
                match storage.appointments.complete_appointment(appt_id) {
                    Ok(()) => println!("[OK] Appointment {} marked as completed.", appt_id),
                    Err(e) => println!("[ERROR] {}", e),
                }
            }
            "8" => {
                let Some(patient_id) = read_u32("Enter Patient ID: ") else {
                    continue;
                };
                storage.appointments.display_patient_history(patient_id);
            }
            "9" => {
                let Some(doctor_id) = read_u32("Enter Doctor ID: ") else {
                    continue;
                };
                storage.appointments.display_doctor_history(doctor_id);
            }
            "10" => {
                let sorted = storage.appointments.get_appointments_sorted_by_datetime();
                if sorted.is_empty() {
                    println!("No appointments found.");
                } else {
                    println!("\n--- Appointments Sorted by Date & Time ({}) ---", sorted.len());
                    for a in sorted {
                        a.display_info();
                    }
                }
            }
            "0" => return,
            _ => println!("[ERROR] Invalid option '{}'.", choice),
        }
    }
}

fn reports_menu(storage: &HospitalStorage) {
    loop {
        println!("\n--- Reports & Analytics ---");
        println!("1. Completed & Cancelled Appointments Report");
        println!("2. Completed Appointment Count & Total Revenue");
        println!("3. Daily Appointment Report");
        println!("4. Doctor-Wise Appointment Statistics");
        println!("0. Back to Main Menu");

        let Some(choice) = read_line_trimmed("Select an option: ") else {
            return;
        };

        match choice.as_str() {
            "1" => storage
                .appointments
                .display_completed_and_cancelled_report(&storage.doctors),
            "2" => {
                let count = storage.appointments.count_completed_appointments();
                let revenue = storage
                    .appointments
                    .calculate_total_revenue(&storage.doctors);
                println!("\n--- Revenue Summary ---");
                println!("Completed Appointments: {}", count);
                println!("Total Consultation Revenue: ${:.2}", revenue);
            }
            "3" => {
                let Some(date) = read_non_empty("Enter Date (YYYY-MM-DD): ") else {
                    continue;
                };
                storage.appointments.display_daily_report(&date);
            }
            "4" => storage
                .appointments
                .display_doctor_wise_statistics(&storage.doctors),
            "0" => return,
            _ => println!("[ERROR] Invalid option '{}'.", choice),
        }
    }
}

fn storage_menu(storage: &mut HospitalStorage) {
    loop {
        println!("\n--- Save / Load Data (JSON) ---");
        println!("1. Save records to JSON file");
        println!("2. Load records from JSON file");
        println!("0. Back to Main Menu");

        let Some(choice) = read_line_trimmed("Select an option: ") else {
            return;
        };

        match choice.as_str() {
            "1" => {
                let path = read_optional_string(&format!(
                    "File path (leave blank for '{}'): ",
                    DEFAULT_STORAGE_PATH
                ))
                .flatten()
                .unwrap_or_else(|| DEFAULT_STORAGE_PATH.to_string());

                match storage.save_to_json(&path) {
                    Ok(()) => println!("[OK] Records saved to '{}'.", path),
                    Err(e) => println!("[ERROR] {}", e),
                }
            }
            "2" => {
                let path = read_optional_string(&format!(
                    "File path (leave blank for '{}'): ",
                    DEFAULT_STORAGE_PATH
                ))
                .flatten()
                .unwrap_or_else(|| DEFAULT_STORAGE_PATH.to_string());

                match HospitalStorage::load_from_json(&path) {
                    Ok(loaded) => {
                        *storage = loaded;
                        println!(
                            "[OK] Loaded {} patients, {} doctors, {} appointments from '{}'.",
                            storage.patients.get_all_patients().len(),
                            storage.doctors.get_all_doctors().len(),
                            storage.appointments.get_all_appointments().len(),
                            path
                        );
                    }
                    Err(e) => println!("[ERROR] {}", e),
                }
            }
            "0" => return,
            _ => println!("[ERROR] Invalid option '{}'.", choice),
        }
    }
}

fn read_line_trimmed(prompt: &str) -> Option<String> {
    print!("{}", prompt);
    let _ = io::stdout().flush();
    let mut input = String::new();
    match io::stdin().read_line(&mut input) {
        Ok(0) => None,
        Ok(_) => Some(input.trim().to_string()),
        Err(_) => None,
    }
}

fn read_non_empty(prompt: &str) -> Option<String> {
    let val = read_line_trimmed(prompt)?;
    if val.is_empty() {
        println!("[ERROR] Input cannot be empty.");
        None
    } else {
        Some(val)
    }
}

fn read_optional_string(prompt: &str) -> Option<Option<String>> {
    let val = read_line_trimmed(prompt)?;
    if val.is_empty() {
        Some(None)
    } else {
        Some(Some(val))
    }
}

fn read_u32(prompt: &str) -> Option<u32> {
    let raw = read_line_trimmed(prompt)?;
    match raw.parse::<u32>() {
        Ok(v) => Some(v),
        Err(_) => {
            println!("[ERROR] Invalid integer '{}'.", raw);
            None
        }
    }
}

fn read_u8(prompt: &str) -> Option<u8> {
    let raw = read_line_trimmed(prompt)?;
    match raw.parse::<u8>() {
        Ok(v) => Some(v),
        Err(_) => {
            println!("[ERROR] Invalid age '{}'. Expected a number 1-130.", raw);
            None
        }
    }
}

fn read_optional_u8(prompt: &str) -> Option<Option<u8>> {
    let raw = read_line_trimmed(prompt)?;
    if raw.is_empty() {
        return Some(None);
    }
    match raw.parse::<u8>() {
        Ok(v) => Some(Some(v)),
        Err(_) => {
            println!("[ERROR] Invalid age '{}'.", raw);
            None
        }
    }
}

fn read_f64(prompt: &str) -> Option<f64> {
    let raw = read_line_trimmed(prompt)?;
    match raw.parse::<f64>() {
        Ok(v) => Some(v),
        Err(_) => {
            println!("[ERROR] Invalid number '{}'.", raw);
            None
        }
    }
}

fn read_optional_f64(prompt: &str) -> Option<Option<f64>> {
    let raw = read_line_trimmed(prompt)?;
    if raw.is_empty() {
        return Some(None);
    }
    match raw.parse::<f64>() {
        Ok(v) => Some(Some(v)),
        Err(_) => {
            println!("[ERROR] Invalid number '{}'.", raw);
            None
        }
    }
}

fn read_gender(prompt: &str) -> Option<Gender> {
    let raw = read_line_trimmed(prompt)?;
    match Gender::from_str_input(&raw) {
        Ok(g) => Some(g),
        Err(msg) => {
            println!("[ERROR] {}", msg);
            None
        }
    }
}

fn read_optional_gender(prompt: &str) -> Option<Option<Gender>> {
    let raw = read_line_trimmed(prompt)?;
    if raw.is_empty() {
        return Some(None);
    }
    match Gender::from_str_input(&raw) {
        Ok(g) => Some(Some(g)),
        Err(msg) => {
            println!("[ERROR] {}", msg);
            None
        }
    }
}

fn read_bool(prompt: &str) -> Option<bool> {
    let raw = read_line_trimmed(prompt)?;
    match raw.to_ascii_lowercase().as_str() {
        "yes" | "y" | "true" | "1" => Some(true),
        "no" | "n" | "false" | "0" => Some(false),
        _ => {
            println!("[ERROR] Invalid input '{}'. Enter yes or no.", raw);
            None
        }
    }
}
