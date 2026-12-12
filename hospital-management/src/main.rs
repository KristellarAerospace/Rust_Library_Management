use std::io::{self, Write};
use hospital_management::{Hospital, Patient, Doctor, Appointment, Gender, PatientStatus, AppointmentStatus};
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
    let mut hospital = Hospital::default();
    loop {
        println!("\n=== HOSPITAL APPOINTMENT & PATIENT MANAGEMENT ===");
        println!("1. Register patient  2. List patients  3. Deactivate patient");
        println!("4. Add doctor        5. List doctors   6. Book appointment");
        println!("7. List appointments 8. Cancel appointment 9. Complete appointment");
        println!("10. Reschedule       11. Reports       0. Exit");
        match read("Choose: ").as_str() {
            "1" => {
                let id = number("Patient ID: ");
                let name = read("Name: ");
                let age = read("Age: ").parse::<u8>().unwrap_or(0);
                let phone = read("Phone: ");
                let gender = match read("Gender (M/F/O): ").to_lowercase().as_str() { "m" => Gender::Male, "f" => Gender::Female, _ => Gender::Other };
                let p = Patient { patient_id:id, name, age, phone, gender, status:PatientStatus::Active };
                match hospital.register_patient(p) { Ok(()) => println!("Patient registered."), Err(e) => println!("{e}") }
            }
            "2" => for p in &hospital.patients { p.display_info(); },
            "3" => { let id=number("Patient ID: "); match hospital.deactivate_patient(id) { Ok(())=>println!("Patient deactivated."),Err(e)=>println!("{e}") } }
            "4" => {
                let d = Doctor { doctor_id:number("Doctor ID: "), name:read("Name: "), specialization:read("Specialization: "),
                    consultation_fee:read("Consultation fee: ").parse().unwrap_or(-1.0), availability:read("Available? (y/n): ").to_lowercase()=="y" };
                match hospital.add_doctor(d) { Ok(())=>println!("Doctor added."),Err(e)=>println!("{e}") }
            }
            "5" => for d in &hospital.doctors { d.display_info(); },
            "6" => {
                let a=Appointment { appointment_id:number("Appointment ID: "), patient_id:number("Patient ID: "), doctor_id:number("Doctor ID: "),
                    appointment_date:read("Date (YYYY-MM-DD): "), appointment_time:read("Time (HH:MM): "), status:AppointmentStatus::Scheduled };
                match hospital.book_appointment(a) { Ok(())=>println!("Appointment booked."),Err(e)=>println!("{e}") }
            }
            "7" => for a in &hospital.appointments { a.display_info(); },
            "8" => { let id=number("Appointment ID: "); match hospital.cancel_appointment(id) { Ok(())=>println!("Appointment cancelled."),Err(e)=>println!("{e}") } }
            "9" => { let id=number("Appointment ID: "); match hospital.complete_appointment(id) { Ok(())=>println!("Appointment completed."),Err(e)=>println!("{e}") } }
            "10" => { let id=number("Appointment ID: "); let date=read("New date: "); let time=read("New time: "); match hospital.reschedule_appointment(id,date,time) { Ok(())=>println!("Rescheduled."),Err(e)=>println!("{e}") } }
            "11" => {
                println!("Completed appointments: {}", hospital.completed_count());
                println!("Cancelled appointments:");
                for a in hospital.cancelled_appointments() { a.display_info(); }
                println!("Completed consultation revenue: {:.2}", hospital.completed_revenue());
                let date=read("Daily report date (YYYY-MM-DD): ");
                for a in hospital.daily_report(&date) { a.display_info(); }
            }
            "0" => { println!("Goodbye."); break; }
            _ => println!("Invalid menu option."),
        }
    }
}
