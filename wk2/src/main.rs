//! Console menus. All business rules live in the library's services.

mod input;

use std::io;
use std::path::Path;

use hospital_management::errors::HospitalError;
use hospital_management::models::{
    Appointment, AppointmentStatus, Doctor, Gender, Patient, PatientStatus,
};
use hospital_management::services::{AppointmentService, Booking, DoctorService, PatientService};
use hospital_management::storage;
use hospital_management::traits::DisplayInfo;

use input::{prompt, prompt_parsed};

const DATA_FILE: &str = "hospital_data.json";

#[derive(Default)]
struct Hospital {
    patients: PatientService,
    doctors: DoctorService,
    appointments: AppointmentService,
}

/// Why a menu action stopped early.
enum ActionError {
    /// A business rule or validation failure: report it and carry on.
    Hospital(HospitalError),
    /// The input stream closed or failed: leave the program.
    Io(io::Error),
}

impl From<HospitalError> for ActionError {
    fn from(error: HospitalError) -> Self {
        Self::Hospital(error)
    }
}

impl From<io::Error> for ActionError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

type ActionResult = Result<(), ActionError>;

fn main() {
    let mut hospital = Hospital::default();
    println!("=== Hospital Appointment & Patient Management System ===");

    loop {
        match main_menu(&mut hospital) {
            Ok(true) => {}
            Ok(false) => break,
            Err(ActionError::Hospital(error)) => println!("Error: {error}"),
            Err(ActionError::Io(error)) => {
                if error.kind() != io::ErrorKind::UnexpectedEof {
                    eprintln!("Input error: {error}");
                }
                break;
            }
        }
    }
    println!("Goodbye.");
}

/// Runs one choice. Returns `false` when the user chooses to exit.
fn main_menu(hospital: &mut Hospital) -> Result<bool, ActionError> {
    println!("\n1. Patients  2. Doctors  3. Appointments  4. Reports  5. Save  6. Load  0. Exit");
    match prompt("Choice")?.as_str() {
        "1" => patient_menu(hospital)?,
        "2" => doctor_menu(hospital)?,
        "3" => appointment_menu(hospital)?,
        "4" => report_menu(hospital)?,
        "5" => {
            storage::save(
                Path::new(DATA_FILE),
                &hospital.patients,
                &hospital.doctors,
                &hospital.appointments,
            )?;
            println!("Saved to {DATA_FILE}.");
        }
        "6" => {
            // Current records are replaced only if the whole file loads.
            let (patients, doctors, appointments) = storage::load(Path::new(DATA_FILE))?;
            *hospital = Hospital {
                patients,
                doctors,
                appointments,
            };
            println!("Loaded from {DATA_FILE}.");
        }
        "0" => return Ok(false),
        _ => println!("Invalid choice."),
    }
    Ok(true)
}

fn show<T: DisplayInfo>(records: &[T]) {
    if records.is_empty() {
        println!("No records found.");
    }
    records.iter().for_each(DisplayInfo::display_info);
}

fn show_refs<T: DisplayInfo>(records: &[&T]) {
    if records.is_empty() {
        println!("No records found.");
    }
    records.iter().for_each(|r| r.display_info());
}

fn read_gender() -> io::Result<Gender> {
    loop {
        match prompt("Gender (m/f/o)")?.to_lowercase().as_str() {
            "m" | "male" => return Ok(Gender::Male),
            "f" | "female" => return Ok(Gender::Female),
            "o" | "other" => return Ok(Gender::Other),
            _ => println!("Enter m, f or o."),
        }
    }
}

fn read_patient(patient_id: u32) -> io::Result<Patient> {
    Ok(Patient {
        patient_id,
        name: prompt("Name")?,
        age: prompt_parsed("Age")?,
        phone: prompt("Phone")?,
        gender: read_gender()?,
        status: PatientStatus::Active,
    })
}

fn read_doctor(doctor_id: u32) -> io::Result<Doctor> {
    Ok(Doctor {
        doctor_id,
        name: prompt("Name")?,
        specialization: prompt("Specialization")?,
        consultation_fee: prompt_parsed("Consultation fee")?,
        availability: true,
    })
}

fn patient_menu(hospital: &mut Hospital) -> ActionResult {
    println!(
        "\n1. Register  2. List all  3. Find by ID  4. Search by name  5. Update\n\
         6. Deactivate  7. Reactivate  8. List active  9. List inactive  10. Sorted by name"
    );
    let patients = &mut hospital.patients;
    match prompt("Choice")?.as_str() {
        "1" => {
            let id = prompt_parsed("Patient ID")?;
            if patients.find(id).is_some() {
                return Err(HospitalError::DuplicatePatientId(id).into());
            }
            patients.register(read_patient(id)?)?;
            println!("Patient registered.");
        }
        "2" => show(patients.all()),
        "3" => patients
            .find(prompt_parsed("Patient ID")?)
            .ok_or(HospitalError::PatientNotFound)?
            .display_info(),
        "4" => show_refs(&patients.search_by_name(&prompt("Name contains")?)),
        "5" => {
            let id = prompt_parsed("Patient ID")?;
            patients
                .find(id)
                .ok_or(HospitalError::PatientNotFound)?
                .display_info();
            println!("Enter the new details.");
            patients.update(read_patient(id)?)?;
            println!("Patient updated.");
        }
        "6" => {
            let id = prompt_parsed("Patient ID")?;
            patients.set_status(id, PatientStatus::Inactive)?;
            println!("Patient deactivated.");
        }
        "7" => {
            let id = prompt_parsed("Patient ID")?;
            patients.set_status(id, PatientStatus::Active)?;
            println!("Patient reactivated.");
        }
        "8" => show_refs(&patients.by_status(PatientStatus::Active)),
        "9" => show_refs(&patients.by_status(PatientStatus::Inactive)),
        "10" => show_refs(&patients.sorted_by_name()),
        _ => println!("Invalid choice."),
    }
    Ok(())
}

fn doctor_menu(hospital: &mut Hospital) -> ActionResult {
    println!(
        "\n1. Add  2. List all  3. Find by ID  4. By specialization  5. Update  6. Set availability"
    );
    let doctors = &mut hospital.doctors;
    match prompt("Choice")?.as_str() {
        "1" => {
            let id = prompt_parsed("Doctor ID")?;
            if doctors.find(id).is_some() {
                return Err(HospitalError::DuplicateDoctorId(id).into());
            }
            doctors.add(read_doctor(id)?)?;
            println!("Doctor added.");
        }
        "2" => show(doctors.all()),
        "3" => doctors
            .find(prompt_parsed("Doctor ID")?)
            .ok_or(HospitalError::DoctorNotFound)?
            .display_info(),
        "4" => show_refs(&doctors.by_specialization(&prompt("Specialization")?)),
        "5" => {
            let id = prompt_parsed("Doctor ID")?;
            doctors
                .find(id)
                .ok_or(HospitalError::DoctorNotFound)?
                .display_info();
            println!("Enter the new details.");
            doctors.update(read_doctor(id)?)?;
            println!("Doctor updated.");
        }
        "6" => {
            let id = prompt_parsed("Doctor ID")?;
            let available = match prompt("Available? (y/n)")?.to_lowercase().as_str() {
                "y" => true,
                "n" => false,
                _ => {
                    println!("Enter y or n. Nothing changed.");
                    return Ok(());
                }
            };
            doctors.set_availability(id, available)?;
            println!("Availability updated.");
        }
        _ => println!("Invalid choice."),
    }
    Ok(())
}

fn appointment_menu(hospital: &mut Hospital) -> ActionResult {
    println!(
        "\n1. Book  2. View all  3. History by patient  4. History by doctor\n\
         5. Reschedule  6. Cancel  7. Complete"
    );
    let Hospital {
        patients,
        doctors,
        appointments,
    } = hospital;
    match prompt("Choice")?.as_str() {
        "1" => {
            let booking = Booking {
                appointment_id: prompt_parsed("Appointment ID")?,
                patient_id: prompt_parsed("Patient ID")?,
                doctor_id: prompt_parsed("Doctor ID")?,
                date: prompt("Date (YYYY-MM-DD)")?,
                time: prompt("Time (HH:MM)")?,
            };
            appointments.book(booking, patients, doctors)?;
            println!("Appointment booked.");
        }
        "2" => show_refs(&appointments.sorted_by_schedule()),
        "3" => {
            let id = prompt_parsed("Patient ID")?;
            patients.find(id).ok_or(HospitalError::PatientNotFound)?;
            show_refs(&appointments.for_patient(id));
        }
        "4" => {
            let id = prompt_parsed("Doctor ID")?;
            doctors.find(id).ok_or(HospitalError::DoctorNotFound)?;
            show_refs(&appointments.for_doctor(id));
        }
        "5" => {
            let id = prompt_parsed("Appointment ID")?;
            let date = prompt("New date (YYYY-MM-DD)")?;
            let time = prompt("New time (HH:MM)")?;
            appointments.reschedule(id, &date, &time, patients, doctors)?;
            println!("Appointment rescheduled.");
        }
        "6" => {
            appointments.cancel(prompt_parsed("Appointment ID")?)?;
            println!("Appointment cancelled.");
        }
        "7" => {
            appointments.complete(prompt_parsed("Appointment ID")?)?;
            println!("Appointment completed.");
        }
        _ => println!("Invalid choice."),
    }
    Ok(())
}

fn report_menu(hospital: &Hospital) -> ActionResult {
    println!("\n1. Completed and cancelled  2. Revenue  3. Daily report  4. Doctor statistics");
    let appointments = &hospital.appointments;
    match prompt("Choice")?.as_str() {
        "1" => {
            let section = |title: &str, list: Vec<&Appointment>| {
                println!("\n{title} ({})", list.len());
                show_refs(&list);
            };
            section(
                "Completed appointments",
                appointments.by_status(AppointmentStatus::Completed),
            );
            section(
                "Cancelled appointments",
                appointments.by_status(AppointmentStatus::Cancelled),
            );
        }
        "2" => println!(
            "Completed appointments: {}\nTotal revenue: {:.2}",
            appointments.completed_count(),
            appointments.total_revenue()
        ),
        "3" => {
            let date = prompt("Date (YYYY-MM-DD)")?;
            hospital_management::models::appointment::validate_date(&date)
                .map_err(HospitalError::Validation)?;
            let list = appointments.on_date(&date);
            println!("\nDaily report for {date}: {} appointment(s)", list.len());
            show_refs(&list);
        }
        "4" => {
            let stats = appointments.doctor_stats(&hospital.doctors);
            if stats.is_empty() {
                println!("No records found.");
            }
            for s in stats {
                let name = hospital
                    .doctors
                    .find(s.doctor_id)
                    .map_or("Unknown", |d| d.name.as_str());
                println!(
                    "{name} (#{}) | scheduled {} | completed {} | cancelled {} | revenue {:.2}",
                    s.doctor_id, s.scheduled, s.completed, s.cancelled, s.revenue
                );
            }
        }
        _ => println!("Invalid choice."),
    }
    Ok(())
}
