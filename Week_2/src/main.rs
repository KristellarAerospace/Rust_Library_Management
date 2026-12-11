
mod models;
mod services;
mod traits;
mod errors;

use std::io::{self, Write};

use models::{
    Appointment, AppointmentStatus, Doctor, Gender, Patient, PatientStatus,
};
use services::Hospital;
use traits::DisplayInfo;

fn read_input(message: &str) -> String {
    let mut input = String::new();

    print!("{}", message);
    io::stdout().flush().unwrap();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    input.trim().to_string()
}

fn read_u32(message: &str) -> u32 {
    loop {
        let input = read_input(message);

        match input.parse::<u32>() {
            Ok(value) => return value,
            Err(_) => println!("Please enter a valid number."),
        }
    }
}

fn read_u8(message: &str) -> u8 {
    loop {
        let input = read_input(message);

        match input.parse::<u8>() {
            Ok(value) => return value,
            Err(_) => println!("Please enter a valid age."),
        }
    }
}

fn pause() {
    let _ = read_input("\nPress Enter to return to the main menu...");
}

fn show_menu() {
    println!("\n========== HOSPITAL MANAGEMENT SYSTEM ==========");
    println!("1. Register Patient");
    println!("2. Display All Patients");
    println!("3. Search Patient");
    println!("4. Deactivate Patient");
    println!("5. Add Doctor");
    println!("6. Display All Doctors");
    println!("7. Search Doctor");
    println!("8. Change Doctor Availability");
    println!("9. Book Appointment");
    println!("10. Display All Appointments");
    println!("11. Cancel Appointment");
    println!("12. Complete Appointment");
    println!("13. Reschedule Appointment");
    println!("14. View Completed Appointments");
    println!("15. View Cancelled Appointments");
    println!("16. View Total Consultation Revenue");
    println!("0. Exit");
    println!("================================================");
}

fn main() {
    let mut hospital = Hospital::default();

    loop {
        show_menu();

        let choice = read_input("Enter your choice: ");

        match choice.as_str() {
            "1" => {
                let patient_id = read_u32("Patient ID: ");
                let name = read_input("Patient name: ");
                let age = read_u8("Patient age: ");
                let phone = read_input("Phone number: ");

                let gender = match read_input(
                    "Gender (1. Male 2. Female 3. Other): "
                ).as_str() {
                    "1" => Gender::Male,
                    "2" => Gender::Female,
                    "3" => Gender::Other,
                    _ => {
                        println!("Invalid gender.");
                        pause();
                        continue;
                    }
                };

                let patient = Patient {
                    patient_id,
                    name,
                    age,
                    phone,
                    gender,
                    status: PatientStatus::Active,
                };

                match hospital.register_patient(patient) {
                    Ok(()) => println!("Patient registered successfully."),
                    Err(error) => println!("Error: {}", error),
                }

                pause();
            }

            "2" => {
                if hospital.patients.is_empty() {
                    println!("No patients registered.");
                } else {
                    for patient in &hospital.patients {
                        patient.display_info();
                        println!("------------------------");
                    }
                }

                pause();
            }

            "3" => {
                let id = read_u32("Enter patient ID: ");

                match hospital.search_patient(id) {
                    Ok(patient) => patient.display_info(),
                    Err(error) => println!("Error: {}", error),
                }

                pause();
            }

            "4" => {
                let id = read_u32("Enter patient ID: ");

                match hospital.deactivate_patient(id) {
                    Ok(()) => println!("Patient deactivated successfully."),
                    Err(error) => println!("Error: {}", error),
                }

                pause();
            }

            "5" => {
                let doctor_id = read_u32("Doctor ID: ");
                let name = read_input("Doctor name: ");
                let specialization = read_input("Specialization: ");

                let consultation_fee = loop {
                    let input = read_input("Consultation fee: ");

                    match input.parse::<f64>() {
                        Ok(value) => break value,
                        Err(_) => println!("Enter a valid fee."),
                    }
                };

                let doctor = Doctor {
                    doctor_id,
                    name,
                    specialization,
                    consultation_fee,
                    availability: true,
                };

                match hospital.add_doctor(doctor) {
                    Ok(()) => println!("Doctor added successfully."),
                    Err(error) => println!("Error: {}", error),
                }

                pause();
            }

            "6" => {
                if hospital.doctors.is_empty() {
                    println!("No doctors registered.");
                } else {
                    for doctor in &hospital.doctors {
                        doctor.display_info();
                        println!("------------------------");
                    }
                }

                pause();
            }

            "7" => {
                let id = read_u32("Enter doctor ID: ");

                match hospital.search_doctor(id) {
                    Ok(doctor) => doctor.display_info(),
                    Err(error) => println!("Error: {}", error),
                }

                pause();
            }

            "8" => {
                let id = read_u32("Enter doctor ID: ");

                let availability = match read_input(
                    "Available? (y/n): "
                ).as_str() {
                    "y" | "Y" => true,
                    "n" | "N" => false,
                    _ => {
                        println!("Invalid choice.");
                        pause();
                        continue;
                    }
                };

                match hospital.change_doctor_availability(id, availability) {
                    Ok(()) => println!("Doctor availability updated."),
                    Err(error) => println!("Error: {}", error),
                }

                pause();
            }

            "9" => {
                let appointment_id = read_u32("Appointment ID: ");
                let patient_id = read_u32("Patient ID: ");
                let doctor_id = read_u32("Doctor ID: ");
                let date = read_input("Appointment date (DD-MM-YYYY): ");
                let time = read_input("Appointment time (HH:MM): ");

                let appointment = Appointment {
                    appointment_id,
                    patient_id,
                    doctor_id,
                    appointment_date: date,
                    appointment_time: time,
                    status: AppointmentStatus::Scheduled,
                };

                match hospital.book_appointment(appointment) {
                    Ok(()) => println!("Appointment booked successfully."),
                    Err(error) => println!("Error: {}", error),
                }

                pause();
            }

            "10" => {
                let appointments = hospital.appointment_history();

                if appointments.is_empty() {
                    println!("No appointments found.");
                } else {
                    for appointment in appointments {
                        appointment.display_info();
                        println!("------------------------");
                    }
                }

                pause();
            }

            "11" => {
                let id = read_u32("Enter appointment ID: ");

                match hospital.cancel_appointment(id) {
                    Ok(()) => println!("Appointment cancelled."),
                    Err(error) => println!("Error: {}", error),
                }

                pause();
            }

            "12" => {
                let id = read_u32("Enter appointment ID: ");

                match hospital.complete_appointment(id) {
                    Ok(()) => println!("Appointment completed."),
                    Err(error) => println!("Error: {}", error),
                }

                pause();
            }

            "13" => {
                let id = read_u32("Enter appointment ID: ");
                let date = read_input("New date (DD-MM-YYYY): ");
                let time = read_input("New time (HH:MM): ");

                match hospital.reschedule_appointment(id, date, time) {
                    Ok(()) => println!("Appointment rescheduled."),
                    Err(error) => println!("Error: {}", error),
                }

                pause();
            }

            "14" => {
                let appointments = hospital.completed_appointments();

                if appointments.is_empty() {
                    println!("No completed appointments.");
                } else {
                    for appointment in appointments {
                        appointment.display_info();
                        println!("------------------------");
                    }
                }

                pause();
            }

            "15" => {
                let appointments = hospital.cancelled_appointments();

                if appointments.is_empty() {
                    println!("No cancelled appointments.");
                } else {
                    for appointment in appointments {
                        appointment.display_info();
                        println!("------------------------");
                    }
                }

                pause();
            }

            "16" => {
                println!(
                    "Completed appointments: {}",
                    hospital.completed_appointment_count()
                );

                println!(
                    "Total consultation revenue: {:.2}",
                    hospital.total_consultation_revenue()
                );

                pause();
            }

            "0" => {
                println!("Exiting Hospital Management System.");
                break;
            }

            _ => {
                println!("Invalid choice. Please try again.");
                pause();
            }
        }
    }
}
