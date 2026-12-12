use std::io::{self, Write};

use week2::errors::HospitalError;
use week2::models::{
    Appointment, AppointmentStatus, Doctor, Gender, Patient,
};
use week2::services::{
    AppointmentService, DoctorService, PatientService,
};
use week2::storage::HospitalStorage;
use week2::traits::DisplayInfo;

// --------------------------------------------------
// INPUT HELPER FUNCTIONS
// --------------------------------------------------

fn read_input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().expect("Failed to flush output");

    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    input.trim().to_string()
}

fn read_u32(prompt: &str) -> u32 {
    loop {
        let input = read_input(prompt);

        match input.parse::<u32>() {
            Ok(value) => return value,
            Err(_) => println!("Please enter a valid positive integer."),
        }
    }
}

fn read_u8(prompt: &str) -> u8 {
    loop {
        let input = read_input(prompt);

        match input.parse::<u8>() {
            Ok(value) => return value,
            Err(_) => println!("Please enter a valid number between 0 and 255."),
        }
    }
}

fn read_f64(prompt: &str) -> f64 {
    loop {
        let input = read_input(prompt);

        match input.parse::<f64>() {
            Ok(value) if value.is_finite() => return value,
            _ => println!("Please enter a valid number."),
        }
    }
}

fn read_gender() -> Gender {
    loop {
        println!("\nSelect Gender:");
        println!("1. Male");
        println!("2. Female");
        println!("3. Other");

        match read_u32("Enter choice: ") {
            1 => return Gender::Male,
            2 => return Gender::Female,
            3 => return Gender::Other,
            _ => println!("Invalid choice. Try again."),
        }
    }
}

fn read_yes_no(prompt: &str) -> bool {
    loop {
        match read_input(prompt).to_lowercase().as_str() {
            "y" | "yes" => return true,
            "n" | "no" => return false,
            _ => println!("Please enter Y or N."),
        }
    }
}

fn print_result(result: Result<(), HospitalError>) {
    match result {
        Ok(()) => println!("\nOperation completed successfully."),
        Err(error) => println!("\nOperation failed: {}", error),
    }
}

// --------------------------------------------------
// PATIENT MANAGEMENT
// --------------------------------------------------

fn patient_menu(storage: &mut HospitalStorage) {
    loop {
        println!("\n========== PATIENT MANAGEMENT ==========");
        println!("1. Register Patient");
        println!("2. Display All Patients");
        println!("3. Search Patient by ID");
        println!("4. Search Patient by Name");
        println!("5. Update Patient Details");
        println!("6. Deactivate Patient");
        println!("7. Display Active Patients");
        println!("8. Display Inactive Patients");
        println!("0. Back to Main Menu");

        match read_u32("Enter choice: ") {
            1 => {
                let patient = Patient {
                    patient_id: read_u32("Enter Patient ID: "),
                    name: read_input("Enter Patient Name: "),
                    age: read_u8("Enter Age: "),
                    phone: read_input("Enter Phone Number: "),
                    gender: read_gender(),
                    status: week2::models::PatientStatus::Active,
                };

                print_result(
                    PatientService::register_patient(storage, patient)
                );
            }

            2 => {
                PatientService::display_all_patients(storage);
            }

            3 => {
                let id = read_u32("Enter Patient ID: ");

                match PatientService::search_patient_by_id(storage, id) {
                    Some(patient) => patient.display_info(),
                    None => println!("Patient not found."),
                }
            }

            4 => {
                let name = read_input("Enter Patient Name: ");

                let patients =
                    PatientService::search_patient_by_name(storage, &name);

                if patients.is_empty() {
                    println!("No matching patients found.");
                } else {
                    for patient in patients {
                        patient.display_info();
                    }
                }
            }

            5 => {
                let id = read_u32("Enter Patient ID to update: ");

                let name = read_input("Enter New Name: ");
                let age = read_u8("Enter New Age: ");
                let phone = read_input("Enter New Phone Number: ");
                let gender = read_gender();

                let result = PatientService::update_patient(
                    storage,
                    id,
                    name,
                    age,
                    phone,
                    gender,
                );

                print_result(result);
            }

            6 => {
                let id = read_u32("Enter Patient ID to deactivate: ");

                let result =
                    PatientService::deactivate_patient(storage, id);

                print_result(result);
            }

            7 => {
                PatientService::display_active_patients(storage);
            }

            8 => {
                PatientService::display_inactive_patients(storage);
            }

            0 => break,

            _ => println!("Invalid choice. Please try again."),
        }
    }
}

// --------------------------------------------------
// DOCTOR MANAGEMENT
// --------------------------------------------------

fn doctor_menu(storage: &mut HospitalStorage) {
    loop {
        println!("\n========== DOCTOR MANAGEMENT ==========");
        println!("1. Add Doctor");
        println!("2. Display All Doctors");
        println!("3. Search Doctor by ID");
        println!("4. Search Doctors by Specialization");
        println!("5. Update Doctor Details");
        println!("6. Change Doctor Availability");
        println!("0. Back to Main Menu");

        match read_u32("Enter choice: ") {
            1 => {
                let doctor = Doctor {
                    doctor_id: read_u32("Enter Doctor ID: "),
                    name: read_input("Enter Doctor Name: "),
                    specialization: read_input("Enter Specialization: "),
                    consultation_fee: read_f64("Enter Consultation Fee: "),
                    availability: read_yes_no(
                        "Is the doctor available? (Y/N): "
                    ),
                };

                print_result(
                    DoctorService::add_doctor(storage, doctor)
                );
            }

            2 => {
                DoctorService::display_all_doctors(storage);
            }

            3 => {
                let id = read_u32("Enter Doctor ID: ");

                match DoctorService::search_doctor_by_id(storage, id) {
                    Some(doctor) => doctor.display_info(),
                    None => println!("Doctor not found."),
                }
            }

            4 => {
                let specialization =
                    read_input("Enter Specialization: ");

                DoctorService::display_doctors_by_specialization(
                    storage,
                    &specialization,
                );
            }

            5 => {
                let id = read_u32("Enter Doctor ID to update: ");

                let name = read_input("Enter New Name: ");
                let specialization =
                    read_input("Enter New Specialization: ");
                let fee = read_f64("Enter New Consultation Fee: ");

                let result = DoctorService::update_doctor(
                    storage,
                    id,
                    name,
                    specialization,
                    fee,
                );

                print_result(result);
            }

            6 => {
                let id = read_u32("Enter Doctor ID: ");

                let availability = read_yes_no(
                    "Set doctor as available? (Y/N): "
                );

                let result =
                    DoctorService::change_doctor_availability(
                        storage,
                        id,
                        availability,
                    );

                print_result(result);
            }

            0 => break,

            _ => println!("Invalid choice. Please try again."),
        }
    }
}

// --------------------------------------------------
// APPOINTMENT MANAGEMENT
// --------------------------------------------------

fn appointment_menu(storage: &mut HospitalStorage) {
    loop {
        println!("\n========== APPOINTMENT MANAGEMENT ==========");
        println!("1. Book Appointment");
        println!("2. Display All Appointments");
        println!("3. View Patient Appointment History");
        println!("4. View Doctor Appointment History");
        println!("5. Reschedule Appointment");
        println!("6. Cancel Appointment");
        println!("7. Complete Appointment");
        println!("0. Back to Main Menu");

        match read_u32("Enter choice: ") {
            1 => {
                let appointment = Appointment {
                    appointment_id: read_u32("Enter Appointment ID: "),
                    patient_id: read_u32("Enter Patient ID: "),
                    doctor_id: read_u32("Enter Doctor ID: "),
                    appointment_date: read_input(
                        "Enter Appointment Date (DD-MM-YYYY): "
                    ),
                    appointment_time: read_input(
                        "Enter Appointment Time (e.g. 10:30 AM): "
                    ),
                    status: AppointmentStatus::Scheduled,
                };

                print_result(
                    AppointmentService::book_appointment(
                        storage,
                        appointment,
                    )
                );
            }

            2 => {
                AppointmentService::display_all_appointments(storage);
            }

            3 => {
                let patient_id = read_u32("Enter Patient ID: ");

                let appointments =
                    AppointmentService::get_patient_appointments(
                        storage,
                        patient_id,
                    );

                if appointments.is_empty() {
                    println!("No appointments found for this patient.");
                } else {
                    println!("\nPatient Appointment History:");

                    for appointment in appointments {
                        appointment.display_info();
                    }
                }
            }

            4 => {
                let doctor_id = read_u32("Enter Doctor ID: ");

                let appointments =
                    AppointmentService::get_doctor_appointments(
                        storage,
                        doctor_id,
                    );

                if appointments.is_empty() {
                    println!("No appointments found for this doctor.");
                } else {
                    println!("\nDoctor Appointment History:");

                    for appointment in appointments {
                        appointment.display_info();
                    }
                }
            }

            5 => {
                let id = read_u32("Enter Appointment ID: ");

                let new_date =
                    read_input("Enter New Date (DD-MM-YYYY): ");

                let new_time =
                    read_input("Enter New Time (e.g. 11:30 AM): ");

                let result =
                    AppointmentService::reschedule_appointment(
                        storage,
                        id,
                        new_date,
                        new_time,
                    );

                print_result(result);
            }

            6 => {
                let id = read_u32("Enter Appointment ID to cancel: ");

                let result =
                    AppointmentService::cancel_appointment(storage, id);

                print_result(result);
            }

            7 => {
                let id = read_u32("Enter Appointment ID to complete: ");

                let result =
                    AppointmentService::complete_appointment(storage, id);

                print_result(result);
            }

            0 => break,

            _ => println!("Invalid choice. Please try again."),
        }
    }
}

// --------------------------------------------------
// REPORTING
// --------------------------------------------------

fn reports_menu(storage: &HospitalStorage) {
    loop {
        println!("\n========== REPORTS ==========");
        println!("1. Daily Appointment Report");
        println!("2. Appointment Statistics");
        println!("3. Display Completed Appointments");
        println!("4. Display Cancelled Appointments");
        println!("5. Display Scheduled Appointments");
        println!("6. Display Appointment Summaries");
        println!("0. Back to Main Menu");

        match read_u32("Enter choice: ") {
            1 => {
                let date =
                    read_input("Enter Date (DD-MM-YYYY): ");

                AppointmentService::display_daily_report(
                    storage,
                    &date,
                );
            }

            2 => {
                AppointmentService::display_appointment_statistics(
                    storage,
                );
            }

            3 => {
                let appointments =
                    AppointmentService::get_completed_appointments(
                        storage,
                    );

                if appointments.is_empty() {
                    println!("No completed appointments.");
                } else {
                    for appointment in appointments {
                        appointment.display_info();
                    }
                }
            }

            4 => {
                let appointments =
                    AppointmentService::get_cancelled_appointments(
                        storage,
                    );

                if appointments.is_empty() {
                    println!("No cancelled appointments.");
                } else {
                    for appointment in appointments {
                        appointment.display_info();
                    }
                }
            }

            5 => {
                let appointments =
                    AppointmentService::get_scheduled_appointments(
                        storage,
                    );

                if appointments.is_empty() {
                    println!("No scheduled appointments.");
                } else {
                    for appointment in appointments {
                        appointment.display_info();
                    }
                }
            }

            6 => {
                let summaries =
                    AppointmentService::get_appointment_summaries(
                        storage,
                    );

                if summaries.is_empty() {
                    println!("No appointment records available.");
                } else {
                    for summary in summaries {
                        println!("{}", summary);
                    }
                }
            }

            0 => break,

            _ => println!("Invalid choice. Please try again."),
        }
    }
}

// --------------------------------------------------
// MAIN APPLICATION
// --------------------------------------------------

fn main() {
    let mut hospital = HospitalStorage::default();

    println!("\n==============================================");
    println!("     HOSPITAL APPOINTMENT MANAGEMENT SYSTEM");
    println!("==============================================");

    loop {
        println!("\n=============== MAIN MENU ===============");
        println!("1. Patient Management");
        println!("2. Doctor Management");
        println!("3. Appointment Management");
        println!("4. Reports");
        println!("0. Exit");
        println!("=========================================");

        match read_u32("Enter your choice: ") {
            1 => patient_menu(&mut hospital),

            2 => doctor_menu(&mut hospital),

            3 => appointment_menu(&mut hospital),

            4 => reports_menu(&hospital),

            0 => {
                println!("\nThank you for using the Hospital Management System!");
                break;
            }

            _ => println!("Invalid choice. Please select again."),
        }
    }
}

