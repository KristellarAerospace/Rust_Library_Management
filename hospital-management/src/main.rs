use std::io::{self, Write};
use hospital_management::{Appointment, Doctor, Gender, Hospital, Patient};
use hospital_management::traits::DisplayInfo;

fn read(prompt: &str) -> String {
    print!("{prompt}");
    let _ = io::stdout().flush();
    let mut value = String::new();
    if io::stdin().read_line(&mut value).is_err() { return String::new(); }
    value.trim().to_string()
}

fn number(prompt: &str) -> u32 { read(prompt).parse().unwrap_or(0) }

fn main() {
    let mut hospital = Hospital::new();
    println!("==============================================");
    println!(" HOSPITAL APPOINTMENT & PATIENT MANAGEMENT");
    println!("==============================================");

    loop {
        println!("\n1. Register patient\n2. Add doctor\n3. Book appointment\n4. Display patients\n5. Display doctors\n6. Display appointments\n7. Cancel appointment\n8. Complete appointment\n9. Reschedule appointment\n10. Reports\n0. Exit");
        match read("Choose an option: ").as_str() {
            "1" => {
                let id = number("Patient ID: ");
                let name = read("Name: ");
                let age = read("Age: ").parse::<u8>().unwrap_or(0);
                let phone = read("Phone: ");
                let gender = match read("Gender (M/F/O): ").to_uppercase().as_str() { "M" => Gender::Male, "F" => Gender::Female, _ => Gender::Other };
                match hospital.register_patient(Patient::new(id, name, age, phone, gender)) { Ok(()) => println!("Patient registered."), Err(e) => println!("Error: {e}") }
            }
            "2" => {
                let id = number("Doctor ID: ");
                let name = read("Name: ");
                let specialization = read("Specialization: ");
                let fee = read("Consultation fee: ").parse::<f64>().unwrap_or(-1.0);
                match hospital.add_doctor(Doctor::new(id, name, specialization, fee)) { Ok(()) => println!("Doctor added."), Err(e) => println!("Error: {e}") }
            }
            "3" => {
                let id = number("Appointment ID: ");
                let patient_id = number("Patient ID: ");
                let doctor_id = number("Doctor ID: ");
                let date = read("Date (YYYY-MM-DD): ");
                let time = read("Time (HH:MM): ");
                match hospital.book_appointment(Appointment::new(id, patient_id, doctor_id, date, time)) { Ok(()) => println!("Appointment booked."), Err(e) => println!("Error: {e}") }
            }
            "4" => for patient in &hospital.patients { patient.display_info(); },
            "5" => for doctor in &hospital.doctors { doctor.display_info(); },
            "6" => for appointment in &hospital.appointments { appointment.display_info(); },
            "7" => { let id = number("Appointment ID: "); match hospital.cancel_appointment(id) { Ok(()) => println!("Appointment cancelled."), Err(e) => println!("Error: {e}") } }
            "8" => { let id = number("Appointment ID: "); match hospital.complete_appointment(id) { Ok(()) => println!("Appointment completed."), Err(e) => println!("Error: {e}") } }
            "9" => { let id = number("Appointment ID: "); let date = read("New date (YYYY-MM-DD): "); let time = read("New time (HH:MM): "); match hospital.reschedule_appointment(id, date, time) { Ok(()) => println!("Appointment rescheduled."), Err(e) => println!("Error: {e}") } }
            "10" => {
                println!("Completed appointments: {}", hospital.completed_count());
                println!("Cancelled appointments: {}", hospital.cancelled_appointments().len());
                println!("Completed consultation revenue: {:.2}", hospital.completed_revenue());
                println!("Completed records:"); for a in hospital.completed_appointments() { a.display_info(); }
                println!("Cancelled records:"); for a in hospital.cancelled_appointments() { a.display_info(); }
            }
            "0" => { println!("Goodbye!"); break; }
            _ => println!("Invalid option. Please choose again."),
        }
    }
}
