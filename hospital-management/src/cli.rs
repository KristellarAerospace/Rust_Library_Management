use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::str::FromStr;

use crate::errors::{HospitalError, HospitalResult};
use crate::models::{Appointment, Doctor, Gender, Patient};
use crate::services::{AppointmentService, DoctorService, PatientService, ReportService};
use crate::storage::{HospitalStorage, DEFAULT_DB_PATH};
use crate::traits::{Calculable, DisplayInfo};

/// Starts the interactive console menu loop backed by the default plain-text database file.
pub fn run() {
    run_with_db(resolve_default_db_path());
}

/// Starts the interactive console menu loop backed by the specified plain-text database file.
pub fn run_with_db(db_path: impl AsRef<Path>) {
    let path_ref = db_path.as_ref();
    let mut storage = match HospitalStorage::open(path_ref) {
        Ok(loaded) => loaded,
        Err(err) => {
            eprintln!("Error: {}", err);
            eprintln!("Cannot start application until the database file is valid or accessible.");
            return;
        }
    };

    println!("============================================================");
    println!("      Hospital Appointment & Patient Management System      ");
    println!("============================================================");
    println!(
        "Database: {} ({} patients, {} doctors, {} appointments)",
        path_ref.display(),
        storage.patients().len(),
        storage.doctors().len(),
        storage.appointments().len()
    );

    loop {
        print_main_menu();
        let Some(choice) = read_line_prompt("Select an option (1-5): ") else {
            println!("\nInput stream closed. Exiting application.");
            break;
        };

        match choice.as_str() {
            "1" => {
                if !patient_menu(&mut storage) {
                    break;
                }
            }
            "2" => {
                if !doctor_menu(&mut storage) {
                    break;
                }
            }
            "3" => {
                if !appointment_menu(&mut storage) {
                    break;
                }
            }
            "4" => {
                if !reports_menu(&storage) {
                    break;
                }
            }
            "5" => {
                println!("Thank you for using the Hospital Management System. Goodbye!");
                break;
            }
            "" => println!("Error: Selection cannot be empty. Please choose 1-5."),
            _ => println!("Error: Invalid selection '{}'. Please choose 1-5.", choice),
        }
    }
}

fn resolve_default_db_path() -> PathBuf {
    let local = PathBuf::from(DEFAULT_DB_PATH);
    if local.exists() {
        return local;
    }

    let nested = PathBuf::from("hospital-management").join(DEFAULT_DB_PATH);
    if nested.exists() {
        return nested;
    }

    local
}

fn print_main_menu() {
    println!("\n------------------------ MAIN MENU -------------------------");
    println!("1. Patient Management");
    println!("2. Doctor Management");
    println!("3. Appointment Management");
    println!("4. Reports & Analytics");
    println!("5. Exit");
    println!("------------------------------------------------------------");
}

fn patient_menu(storage: &mut HospitalStorage) -> bool {
    loop {
        println!("\n-------------------- PATIENT MANAGEMENT --------------------");
        println!("1. Register New Patient");
        println!("2. Display All Patients");
        println!("3. Display All Patients (Sorted by Name)");
        println!("4. Search Patient by ID");
        println!("5. Search Patients by Name");
        println!("6. Update Patient Details");
        println!("7. Deactivate Patient");
        println!("8. Display Active Patients");
        println!("9. Display Inactive Patients");
        println!("0. Back to Main Menu");
        println!("------------------------------------------------------------");

        let Some(choice) = read_line_prompt("Select an option (0-9): ") else {
            println!("\nInput stream closed. Exiting application.");
            return false;
        };

        let continue_running = match choice.as_str() {
            "1" => handle_register_patient(storage),
            "2" => {
                let patients: Vec<&Patient> =
                    PatientService::get_all_patients(storage).iter().collect();
                print_records("All Patients", &patients);
                true
            }
            "3" => {
                let patients = PatientService::get_patients_sorted_by_name(storage);
                print_records("All Patients (Sorted by Name)", &patients);
                true
            }
            "4" => handle_search_patient_by_id(storage),
            "5" => handle_search_patients_by_name(storage),
            "6" => handle_update_patient(storage),
            "7" => handle_deactivate_patient(storage),
            "8" => {
                let active = PatientService::get_active_patients(storage);
                print_records("Active Patients", &active);
                true
            }
            "9" => {
                let inactive = PatientService::get_inactive_patients(storage);
                print_records("Inactive Patients", &inactive);
                true
            }
            "0" => return true,
            "" => {
                println!("Error: Selection cannot be empty.");
                true
            }
            _ => {
                println!("Error: Invalid option '{}'. Please choose 0-9.", choice);
                true
            }
        };

        if !continue_running {
            return false;
        }
    }
}

fn handle_register_patient(storage: &mut HospitalStorage) -> bool {
    println!("\n--- Register New Patient ---");
    let Some(id_res) = read_u32("Patient ID (positive integer): ") else {
        return false;
    };
    let Some(name_res) = read_required_string("Full Name: ") else {
        return false;
    };
    let Some(age_res) = read_u8("Age (1-150): ") else {
        return false;
    };
    let Some(phone_res) = read_required_string("Phone Number: ") else {
        return false;
    };
    let Some(gender_res) = read_gender("Gender (Male/Female/Other or M/F/O): ") else {
        return false;
    };

    let outcome = (|| -> HospitalResult<String> {
        let patient = Patient::new(id_res?, name_res?, age_res?, phone_res?, gender_res?);
        let saved = PatientService::register_patient(storage, patient)?;
        Ok(saved.display_info())
    })();

    print_outcome("Patient registered successfully", outcome);
    true
}

fn handle_search_patient_by_id(storage: &HospitalStorage) -> bool {
    let Some(id_res) = read_u32("Enter Patient ID to search: ") else {
        return false;
    };
    match id_res {
        Ok(id) => match PatientService::find_patient_by_id(storage, id) {
            Some(patient) => println!("Found: {}", patient.display_info()),
            None => println!("Error: {}", HospitalError::PatientNotFound(id)),
        },
        Err(err) => println!("Error: {}", err),
    }
    true
}

fn handle_search_patients_by_name(storage: &HospitalStorage) -> bool {
    let Some(query_res) = read_required_string("Enter patient name to search: ") else {
        return false;
    };
    match query_res.and_then(|q| PatientService::search_patients_by_name(storage, &q)) {
        Ok(matches) => print_records("Matching Patients", &matches),
        Err(err) => println!("Error: {}", err),
    }
    true
}

fn handle_update_patient(storage: &mut HospitalStorage) -> bool {
    println!("\n--- Update Patient Details ---");
    let Some(id_res) = read_u32("Patient ID to update: ") else {
        return false;
    };
    let Some(name_res) = read_required_string("New Full Name: ") else {
        return false;
    };
    let Some(age_res) = read_u8("New Age (1-150): ") else {
        return false;
    };
    let Some(phone_res) = read_required_string("New Phone Number: ") else {
        return false;
    };
    let Some(gender_res) = read_gender("New Gender (Male/Female/Other or M/F/O): ") else {
        return false;
    };

    let outcome = (|| -> HospitalResult<String> {
        let updated = PatientService::update_patient(
            storage,
            id_res?,
            name_res?,
            age_res?,
            phone_res?,
            gender_res?,
        )?;
        Ok(updated.display_info())
    })();

    print_outcome("Patient updated successfully", outcome);
    true
}

fn handle_deactivate_patient(storage: &mut HospitalStorage) -> bool {
    let Some(id_res) = read_u32("Enter Patient ID to deactivate: ") else {
        return false;
    };
    let outcome = id_res
        .and_then(|id| PatientService::deactivate_patient(storage, id).map(|p| p.display_info()));
    print_outcome("Patient deactivated successfully", outcome);
    true
}

fn doctor_menu(storage: &mut HospitalStorage) -> bool {
    loop {
        println!("\n-------------------- DOCTOR MANAGEMENT ---------------------");
        println!("1. Add New Doctor");
        println!("2. Display All Doctors");
        println!("3. Search Doctor by ID");
        println!("4. Search / Display Doctors by Specialization");
        println!("5. Update Doctor Information");
        println!("6. Change Doctor Availability");
        println!("0. Back to Main Menu");
        println!("------------------------------------------------------------");

        let Some(choice) = read_line_prompt("Select an option (0-6): ") else {
            println!("\nInput stream closed. Exiting application.");
            return false;
        };

        let continue_running = match choice.as_str() {
            "1" => handle_add_doctor(storage),
            "2" => {
                let doctors: Vec<&Doctor> =
                    DoctorService::get_all_doctors(storage).iter().collect();
                print_records("All Doctors", &doctors);
                true
            }
            "3" => handle_search_doctor_by_id(storage),
            "4" => handle_search_doctors_by_specialization(storage),
            "5" => handle_update_doctor(storage),
            "6" => handle_change_doctor_availability(storage),
            "0" => return true,
            "" => {
                println!("Error: Selection cannot be empty.");
                true
            }
            _ => {
                println!("Error: Invalid option '{}'. Please choose 0-6.", choice);
                true
            }
        };

        if !continue_running {
            return false;
        }
    }
}

fn handle_add_doctor(storage: &mut HospitalStorage) -> bool {
    println!("\n--- Add New Doctor ---");
    let Some(id_res) = read_u32("Doctor ID (positive integer): ") else {
        return false;
    };
    let Some(name_res) = read_required_string("Doctor Name: ") else {
        return false;
    };
    let Some(spec_res) = read_required_string("Specialization: ") else {
        return false;
    };
    let Some(fee_res) = read_f64("Consultation Fee (positive amount): ") else {
        return false;
    };
    let Some(avail_res) = read_bool("Available for booking? (yes/no): ") else {
        return false;
    };

    let outcome = (|| -> HospitalResult<String> {
        let doctor = Doctor::new(id_res?, name_res?, spec_res?, fee_res?, avail_res?);
        let saved = DoctorService::add_doctor(storage, doctor)?;
        Ok(format!(
            "{} (Calculated Fee: ${:.2})",
            saved.display_info(),
            saved.calculate_fee()
        ))
    })();

    print_outcome("Doctor added successfully", outcome);
    true
}

fn handle_search_doctor_by_id(storage: &HospitalStorage) -> bool {
    let Some(id_res) = read_u32("Enter Doctor ID to search: ") else {
        return false;
    };
    match id_res {
        Ok(id) => match DoctorService::find_doctor_by_id(storage, id) {
            Some(doctor) => println!("Found: {}", doctor.display_info()),
            None => println!("Error: {}", HospitalError::DoctorNotFound(id)),
        },
        Err(err) => println!("Error: {}", err),
    }
    true
}

fn handle_search_doctors_by_specialization(storage: &HospitalStorage) -> bool {
    let Some(spec_res) = read_required_string("Enter specialization to search: ") else {
        return false;
    };
    match spec_res.and_then(|s| DoctorService::search_doctors_by_specialization(storage, &s)) {
        Ok(doctors) => print_records("Doctors Matching Specialization", &doctors),
        Err(err) => println!("Error: {}", err),
    }
    true
}

fn handle_update_doctor(storage: &mut HospitalStorage) -> bool {
    println!("\n--- Update Doctor Information ---");
    let Some(id_res) = read_u32("Doctor ID to update: ") else {
        return false;
    };
    let Some(name_res) = read_required_string("New Doctor Name: ") else {
        return false;
    };
    let Some(spec_res) = read_required_string("New Specialization: ") else {
        return false;
    };
    let Some(fee_res) = read_f64("New Consultation Fee: ") else {
        return false;
    };

    let outcome = (|| -> HospitalResult<String> {
        let updated =
            DoctorService::update_doctor(storage, id_res?, name_res?, spec_res?, fee_res?)?;
        Ok(updated.display_info())
    })();

    print_outcome("Doctor updated successfully", outcome);
    true
}

fn handle_change_doctor_availability(storage: &mut HospitalStorage) -> bool {
    let Some(id_res) = read_u32("Doctor ID: ") else {
        return false;
    };
    let Some(avail_res) = read_bool("Set Available? (yes/no): ") else {
        return false;
    };

    let outcome = (|| -> HospitalResult<String> {
        let updated = DoctorService::set_doctor_availability(storage, id_res?, avail_res?)?;
        Ok(updated.display_info())
    })();

    print_outcome("Doctor availability updated", outcome);
    true
}

fn appointment_menu(storage: &mut HospitalStorage) -> bool {
    loop {
        println!("\n------------------ APPOINTMENT MANAGEMENT ------------------");
        println!("1. Book Appointment");
        println!("2. View All Appointments");
        println!("3. View All Appointments (Sorted by Date & Time)");
        println!("4. Search Appointments by Patient ID");
        println!("5. Search Appointments by Doctor ID");
        println!("6. Reschedule Appointment");
        println!("7. Cancel Appointment");
        println!("8. Complete Appointment");
        println!("9. Display Patient Appointment History");
        println!("10. Display Doctor Appointment History");
        println!("0. Back to Main Menu");
        println!("------------------------------------------------------------");

        let Some(choice) = read_line_prompt("Select an option (0-10): ") else {
            println!("\nInput stream closed. Exiting application.");
            return false;
        };

        let continue_running = match choice.as_str() {
            "1" => handle_book_appointment(storage),
            "2" => {
                let appts: Vec<&Appointment> = AppointmentService::get_all_appointments(storage)
                    .iter()
                    .collect();
                print_records("All Appointments", &appts);
                true
            }
            "3" => {
                let appts = AppointmentService::get_appointments_sorted(storage);
                print_records("All Appointments (Sorted by Date & Time)", &appts);
                true
            }
            "4" => handle_search_appointments_by_patient(storage),
            "5" => handle_search_appointments_by_doctor(storage),
            "6" => handle_reschedule_appointment(storage),
            "7" => handle_cancel_appointment(storage),
            "8" => handle_complete_appointment(storage),
            "9" => handle_patient_history(storage),
            "10" => handle_doctor_history(storage),
            "0" => return true,
            "" => {
                println!("Error: Selection cannot be empty.");
                true
            }
            _ => {
                println!("Error: Invalid option '{}'. Please choose 0-10.", choice);
                true
            }
        };

        if !continue_running {
            return false;
        }
    }
}

fn handle_book_appointment(storage: &mut HospitalStorage) -> bool {
    println!("\n--- Book Appointment ---");
    let Some(appt_id_res) = read_u32("Appointment ID (positive integer): ") else {
        return false;
    };
    let Some(patient_id_res) = read_u32("Patient ID: ") else {
        return false;
    };
    let Some(doctor_id_res) = read_u32("Doctor ID: ") else {
        return false;
    };
    let Some(date_res) = read_required_string("Appointment Date (YYYY-MM-DD): ") else {
        return false;
    };
    let Some(time_res) = read_required_string("Appointment Time (HH:MM, 24-hour): ") else {
        return false;
    };

    let outcome = (|| -> HospitalResult<String> {
        let appointment = Appointment::new(
            appt_id_res?,
            patient_id_res?,
            doctor_id_res?,
            date_res?,
            time_res?,
        );
        let booked_id = appointment.appointment_id;
        let booked_info =
            AppointmentService::book_appointment(storage, appointment)?.display_info();
        let fee = AppointmentService::calculate_appointment_fee(storage, booked_id)?;
        Ok(format!("{} | Fee: ${:.2}", booked_info, fee))
    })();

    print_outcome("Appointment booked successfully", outcome);
    true
}

fn handle_search_appointments_by_patient(storage: &HospitalStorage) -> bool {
    let Some(id_res) = read_u32("Enter Patient ID: ") else {
        return false;
    };
    match id_res {
        Ok(id) => {
            let results = AppointmentService::search_by_patient_id(storage, id);
            print_records(&format!("Appointments for Patient ID {}", id), &results);
        }
        Err(err) => println!("Error: {}", err),
    }
    true
}

fn handle_search_appointments_by_doctor(storage: &HospitalStorage) -> bool {
    let Some(id_res) = read_u32("Enter Doctor ID: ") else {
        return false;
    };
    match id_res {
        Ok(id) => {
            let results = AppointmentService::search_by_doctor_id(storage, id);
            print_records(&format!("Appointments for Doctor ID {}", id), &results);
        }
        Err(err) => println!("Error: {}", err),
    }
    true
}

fn handle_reschedule_appointment(storage: &mut HospitalStorage) -> bool {
    println!("\n--- Reschedule Appointment ---");
    let Some(id_res) = read_u32("Appointment ID to reschedule: ") else {
        return false;
    };
    let Some(date_res) = read_required_string("New Appointment Date (YYYY-MM-DD): ") else {
        return false;
    };
    let Some(time_res) = read_required_string("New Appointment Time (HH:MM, 24-hour): ") else {
        return false;
    };

    let outcome = (|| -> HospitalResult<String> {
        let updated =
            AppointmentService::reschedule_appointment(storage, id_res?, date_res?, time_res?)?;
        Ok(updated.display_info())
    })();

    print_outcome("Appointment rescheduled successfully", outcome);
    true
}

fn handle_cancel_appointment(storage: &mut HospitalStorage) -> bool {
    let Some(id_res) = read_u32("Appointment ID to cancel: ") else {
        return false;
    };
    let outcome = id_res.and_then(|id| {
        AppointmentService::cancel_appointment(storage, id).map(|a| a.display_info())
    });
    print_outcome("Appointment cancelled successfully", outcome);
    true
}

fn handle_complete_appointment(storage: &mut HospitalStorage) -> bool {
    let Some(id_res) = read_u32("Appointment ID to complete: ") else {
        return false;
    };
    let outcome = id_res.and_then(|id| {
        AppointmentService::complete_appointment(storage, id).map(|a| a.display_info())
    });
    print_outcome("Appointment marked as completed", outcome);
    true
}

fn handle_patient_history(storage: &HospitalStorage) -> bool {
    let Some(id_res) = read_u32("Enter Patient ID for history: ") else {
        return false;
    };
    match id_res.and_then(|id| AppointmentService::get_patient_history(storage, id)) {
        Ok(history) => print_records("Patient Appointment History", &history),
        Err(err) => println!("Error: {}", err),
    }
    true
}

fn handle_doctor_history(storage: &HospitalStorage) -> bool {
    let Some(id_res) = read_u32("Enter Doctor ID for history: ") else {
        return false;
    };
    match id_res.and_then(|id| AppointmentService::get_doctor_history(storage, id)) {
        Ok(history) => print_records("Doctor Appointment History", &history),
        Err(err) => println!("Error: {}", err),
    }
    true
}

fn reports_menu(storage: &HospitalStorage) -> bool {
    loop {
        println!("\n------------------- REPORTS & ANALYTICS --------------------");
        println!("1. Completed Appointments & Count");
        println!("2. Cancelled Appointments Report");
        println!("3. Total Consultation Revenue (Completed Appointments)");
        println!("4. Daily Appointment Report");
        println!("5. Doctor-Wise Appointment Statistics");
        println!("6. Doctors Grouped by Specialization");
        println!("7. Search Doctors by Specialization");
        println!("8. Active Patients Report");
        println!("0. Back to Main Menu");
        println!("------------------------------------------------------------");

        let Some(choice) = read_line_prompt("Select an option (0-8): ") else {
            println!("\nInput stream closed. Exiting application.");
            return false;
        };

        let continue_running = match choice.as_str() {
            "1" => {
                let completed = ReportService::completed_appointments(storage);
                let count = ReportService::completed_appointments_count(storage);
                print_records("Completed Appointments", &completed);
                println!("Total Completed Appointments: {}", count);
                true
            }
            "2" => {
                let summaries = ReportService::cancelled_appointment_summaries(storage);
                println!("\n--- Cancelled Appointments ({}) ---", summaries.len());
                if summaries.is_empty() {
                    println!("No cancelled appointments found.");
                } else {
                    for line in summaries {
                        println!("  - {}", line);
                    }
                }
                true
            }
            "3" => {
                let count = ReportService::completed_appointments_count(storage);
                let revenue = ReportService::total_completed_revenue(storage);
                println!("\n--- Consultation Revenue Summary ---");
                println!("Completed Appointments : {}", count);
                println!("Total Revenue          : ${:.2}", revenue);
                true
            }
            "4" => {
                let Some(date_res) = read_required_string("Enter date (YYYY-MM-DD): ") else {
                    return false;
                };
                match date_res.and_then(|d| ReportService::daily_appointment_report(storage, &d)) {
                    Ok(daily) => print_records("Daily Appointment Report", &daily),
                    Err(err) => println!("Error: {}", err),
                }
                true
            }
            "5" => {
                let stats = ReportService::doctor_wise_statistics(storage);
                let stat_refs: Vec<_> = stats.iter().collect();
                print_records("Doctor-Wise Appointment Statistics", &stat_refs);
                true
            }
            "6" => {
                let grouped = ReportService::doctors_grouped_by_specialization(storage);
                println!("\n--- Doctors Grouped by Specialization ---");
                if grouped.is_empty() {
                    println!("No doctors registered.");
                } else {
                    for (specialization, doctors) in grouped {
                        println!("\n[{}]", specialization);
                        for line in ReportService::format_records(&doctors) {
                            println!("  - {}", line);
                        }
                    }
                }
                true
            }
            "7" => {
                let Some(spec_res) = read_required_string("Enter specialization: ") else {
                    return false;
                };
                match spec_res.and_then(|s| ReportService::doctors_by_specialization(storage, &s)) {
                    Ok(doctors) => print_records("Doctors by Specialization", &doctors),
                    Err(err) => println!("Error: {}", err),
                }
                true
            }
            "8" => {
                let active = ReportService::active_patients(storage);
                print_records("Active Patients Report", &active);
                true
            }
            "0" => return true,
            "" => {
                println!("Error: Selection cannot be empty.");
                true
            }
            _ => {
                println!("Error: Invalid option '{}'. Please choose 0-8.", choice);
                true
            }
        };

        if !continue_running {
            return false;
        }
    }
}

fn print_records<T: DisplayInfo>(title: &str, records: &[&T]) {
    println!("\n--- {} ({}) ---", title, records.len());
    if records.is_empty() {
        println!("No records found.");
        return;
    }
    for formatted in ReportService::format_records(records) {
        println!("  - {}", formatted);
    }
}

fn print_outcome(success_label: &str, outcome: HospitalResult<String>) {
    match outcome {
        Ok(details) => println!("Success: {}\n  {}", success_label, details),
        Err(err) => println!("Error: {}", err),
    }
}

fn read_line_prompt(prompt: &str) -> Option<String> {
    print!("{}", prompt);
    let _ = io::stdout().flush();

    let mut buffer = String::new();
    match io::stdin().read_line(&mut buffer) {
        Ok(0) => None,
        Ok(_) => Some(buffer.trim().to_string()),
        Err(_) => None,
    }
}

fn read_required_string(prompt: &str) -> Option<HospitalResult<String>> {
    let raw = read_line_prompt(prompt)?;
    if raw.is_empty() {
        Some(Err(HospitalError::InvalidInput(
            "Input cannot be empty.".to_string(),
        )))
    } else {
        Some(Ok(raw))
    }
}

fn read_u32(prompt: &str) -> Option<HospitalResult<u32>> {
    let raw = read_line_prompt(prompt)?;
    if raw.is_empty() {
        return Some(Err(HospitalError::InvalidInput(
            "Numeric value cannot be empty.".to_string(),
        )));
    }
    Some(raw.parse::<u32>().map_err(|_| {
        HospitalError::InvalidInput(format!("'{}' is not a valid positive integer.", raw))
    }))
}

fn read_u8(prompt: &str) -> Option<HospitalResult<u8>> {
    let raw = read_line_prompt(prompt)?;
    if raw.is_empty() {
        return Some(Err(HospitalError::InvalidInput(
            "Age cannot be empty.".to_string(),
        )));
    }
    Some(
        raw.parse::<u8>().map_err(|_| {
            HospitalError::InvalidInput(format!("'{}' is not a valid age (1-150).", raw))
        }),
    )
}

fn read_f64(prompt: &str) -> Option<HospitalResult<f64>> {
    let raw = read_line_prompt(prompt)?;
    if raw.is_empty() {
        return Some(Err(HospitalError::InvalidInput(
            "Amount cannot be empty.".to_string(),
        )));
    }
    Some(raw.parse::<f64>().map_err(|_| {
        HospitalError::InvalidInput(format!("'{}' is not a valid decimal number.", raw))
    }))
}

fn read_bool(prompt: &str) -> Option<HospitalResult<bool>> {
    let raw = read_line_prompt(prompt)?;
    match raw.to_ascii_lowercase().as_str() {
        "y" | "yes" | "true" | "1" => Some(Ok(true)),
        "n" | "no" | "false" | "0" => Some(Ok(false)),
        "" => Some(Err(HospitalError::InvalidInput(
            "Availability choice cannot be empty.".to_string(),
        ))),
        _ => Some(Err(HospitalError::InvalidInput(
            "Please enter yes (y) or no (n).".to_string(),
        ))),
    }
}

fn read_gender(prompt: &str) -> Option<HospitalResult<Gender>> {
    let raw = read_line_prompt(prompt)?;
    if raw.is_empty() {
        return Some(Err(HospitalError::InvalidInput(
            "Gender cannot be empty.".to_string(),
        )));
    }
    Some(Gender::from_str(&raw))
}
