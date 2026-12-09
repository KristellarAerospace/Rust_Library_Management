//! Console menu for the hospital system. This file has no business rules. It
//! reads a choice, collects the fields, calls one `Storage` method and prints
//! the result. Every failure comes back as a `HospitalError`, gets printed,
//! and the loop carries on, so bad input can't crash the program.
//!
//! A few UI choices I made on purpose:
//! - The menu prints once at start and again on `m`. Reprinting 20 lines after
//!   every action pushed the actual result off the screen.
//! - Every listing gets a header row, and an empty one says "No records.".
//! - Confirmations name the record ("Booked appointment 101"), so a scrollback
//!   reads like a log of what happened.

use std::io::{self, Write};
use std::str::FromStr;

use hospital_management::errors::HospitalError;
use hospital_management::models::{Appointment, AppointmentStatus, Doctor, Patient, PatientStatus};
use hospital_management::storage::Storage;
use hospital_management::traits::DisplayInfo;

const MENU: &str = "
Patients                      Doctors                         Appointments
  1  Register                   8  Add                          14  Book
  2  List all                   9  List all                     15  List all
  3  Find by ID                10  Find by ID                   16  History for a patient
  4  Search by name            11  List by specialization       17  History for a doctor
  5  Update                    12  Update                       18  Reschedule
  6  Deactivate                13  Set availability             19  Cancel
  7  Active / inactive                                          20  Complete

Reports
 21  Completed and cancelled, with revenue
 22  Daily schedule

  m  Show this menu             0  Exit";

fn main() {
    let mut hospital = Storage::default();
    println!("Hospital Appointment & Patient Management");
    println!("{MENU}");
    loop {
        println!();
        let choice = read("Choice (m for menu)");
        match choice.as_str() {
            "0" => break,
            "m" | "M" => println!("{MENU}"),
            _ => {
                if let Err(e) = run(&mut hospital, &choice) {
                    println!("Error: {e}");
                }
            }
        }
    }
}

/// Runs one menu action. Each arm uses `?`, so the first bad field or failed
/// rule jumps straight back to `main` with its error.
fn run(h: &mut Storage, choice: &str) -> Result<(), HospitalError> {
    match choice {
        "1" => {
            let id = parse("Patient ID")?;
            h.register_patient(read_patient(id)?)?;
            println!("Registered patient {id}.");
        }
        "2" => show(Patient::HEADER, h.patients()),
        "3" => {
            let p = h.patient(parse("Patient ID")?);
            show(Patient::HEADER, [p.ok_or(HospitalError::PatientNotFound)?]);
        }
        "4" => show(
            Patient::HEADER,
            h.search_patients_by_name(&read("Name contains")),
        ),
        "5" => {
            let id = parse("Patient ID")?;
            // I check the ID before asking for four more fields that would just be thrown away.
            h.patient(id).ok_or(HospitalError::PatientNotFound)?;
            h.update_patient(read_patient(id)?)?;
            println!("Updated patient {id}.");
        }
        "6" => {
            let id = parse("Patient ID")?;
            h.deactivate_patient(id)?;
            println!("Deactivated patient {id}.");
        }
        "7" => {
            println!("Active");
            show(Patient::HEADER, h.patients_by_status(PatientStatus::Active));
            println!("\nInactive");
            show(
                Patient::HEADER,
                h.patients_by_status(PatientStatus::Inactive),
            );
        }
        "8" => {
            let id = parse("Doctor ID")?;
            h.add_doctor(read_doctor(id)?)?;
            println!("Added doctor {id}.");
        }
        "9" => show(Doctor::HEADER, h.doctors()),
        "10" => {
            let d = h.doctor(parse("Doctor ID")?);
            show(Doctor::HEADER, [d.ok_or(HospitalError::DoctorNotFound)?]);
        }
        "11" => show(
            Doctor::HEADER,
            h.doctors_by_specialization(&read("Specialization")),
        ),
        "12" => {
            let id = parse("Doctor ID")?;
            h.doctor(id).ok_or(HospitalError::DoctorNotFound)?;
            h.update_doctor(read_doctor(id)?)?;
            println!("Updated doctor {id}.");
        }
        "13" => {
            let id = parse("Doctor ID")?;
            let available = yes_no("Available (y/n)")?;
            h.set_doctor_availability(id, available)?;
            let state = if available {
                "available"
            } else {
                "unavailable"
            };
            println!("Doctor {id} is now {state}.");
        }
        "14" => {
            let id = parse("Appointment ID")?;
            // Function arguments are evaluated left to right, so the prompts come out in this order.
            h.book_appointment(Appointment::new(
                id,
                parse("Patient ID")?,
                parse("Doctor ID")?,
                &read("Date (YYYY-MM-DD)"),
                &read("Time (HH:MM)"),
            ))?;
            println!("Booked appointment {id}.");
        }
        "15" => show(Appointment::HEADER, h.appointments()),
        "16" => show(
            Appointment::HEADER,
            h.appointments_for_patient(parse("Patient ID")?),
        ),
        "17" => show(
            Appointment::HEADER,
            h.appointments_for_doctor(parse("Doctor ID")?),
        ),
        "18" => {
            let id = parse("Appointment ID")?;
            let date = read("New date (YYYY-MM-DD)");
            let time = read("New time (HH:MM)");
            h.reschedule_appointment(id, &date, &time)?;
            println!("Moved appointment {id} to {date} {time}.");
        }
        "19" => {
            let id = parse("Appointment ID")?;
            h.cancel_appointment(id)?;
            println!("Cancelled appointment {id}. The slot is free again.");
        }
        "20" => {
            let id = parse("Appointment ID")?;
            h.complete_appointment(id)?;
            println!("Completed appointment {id}.");
        }
        "21" => {
            let completed = h.appointments_by_status(AppointmentStatus::Completed);
            let cancelled = h.appointments_by_status(AppointmentStatus::Cancelled);
            println!("Completed: {}", completed.len());
            show(Appointment::HEADER, completed);
            println!("\nCancelled: {}", cancelled.len());
            show(Appointment::HEADER, cancelled);
            println!(
                "\nRevenue from completed appointments: {:.2}",
                h.total_revenue()
            );
        }
        "22" => show(
            Appointment::HEADER,
            h.daily_report(&read("Date (YYYY-MM-DD)")),
        ),
        _ => {
            return Err(HospitalError::Invalid(format!(
                "'{choice}' is not on the menu (type m to see it)"
            )));
        }
    }
    Ok(())
}

/// Asks for every patient field except the ID, which the caller already has.
fn read_patient(id: u32) -> Result<Patient, HospitalError> {
    Ok(Patient::new(
        id,
        &read("Name"),
        parse("Age")?,
        &read("Phone"),
        parse("Gender (M/F/O)")?,
    ))
}

fn read_doctor(id: u32) -> Result<Doctor, HospitalError> {
    Ok(Doctor::new(
        id,
        &read("Name"),
        &read("Specialization"),
        parse("Consultation fee")?,
    ))
}

/// Prints a header and then one row per record, or "No records." so an empty
/// result never looks like nothing happened. It takes anything iterable over
/// `&T`, so slices, the `Vec<&T>` the services return and a one-item array all
/// work without cloning.
fn show<'a, T: DisplayInfo + 'a>(header: &str, items: impl IntoIterator<Item = &'a T>) {
    let mut items = items.into_iter().peekable();
    if items.peek().is_none() {
        println!("No records.");
        return;
    }
    println!("{header}");
    items.for_each(DisplayInfo::display_info);
}

/// Prompts and reads one trimmed line. EOF (Ctrl-D) or a broken stdin exits
/// cleanly. Otherwise piping a script in would spin forever on empty reads.
fn read(label: &str) -> String {
    print!("{label}: ");
    // If flushing stdout fails, the prompt just shows up late. Nothing is lost, so I don't treat it as an error.
    let _ = io::stdout().flush();
    let mut line = String::new();
    match io::stdin().read_line(&mut line) {
        Ok(0) | Err(_) => {
            println!();
            std::process::exit(0);
        }
        Ok(_) => line.trim().to_string(),
    }
}

/// Reads a line and parses it as `T`, turning a parse failure into a
/// `HospitalError` the menu can print, e.g. "'abc' is not a valid Age".
fn parse<T: FromStr>(label: &str) -> Result<T, HospitalError> {
    let raw = read(label);
    raw.parse()
        .map_err(|_| HospitalError::Invalid(format!("'{raw}' is not a valid {label}")))
}

/// y/yes/n/no in any case. Staff type "y", not "true".
fn yes_no(label: &str) -> Result<bool, HospitalError> {
    match read(label).to_ascii_lowercase().as_str() {
        "y" | "yes" => Ok(true),
        "n" | "no" => Ok(false),
        other => Err(HospitalError::Invalid(format!("'{other}' is not y or n"))),
    }
}
