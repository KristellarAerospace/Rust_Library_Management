use std::io;

use crate::models::appointment::{Appointment, AppointmentStatus};
use crate::models::patient::{Patient, PatientStatus};
use crate::models::doctor::Doctor;
use crate::errors::HospitalError;

pub fn book_appointment(
    appointments: &mut Vec<Appointment>,
    patients: &Vec<Patient>,
    doctors: &Vec<Doctor>,
) {
    let mut input = String::new();

    println!("Enter Appointment ID:");
    io::stdin().read_line(&mut input).unwrap();

    let appointment_id: u32 = match input.trim().parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Invalid Appointment ID!");
            return;
        }
    };

    if appointments.iter().any(|a| a.appointment_id == appointment_id) {
        println!("Appointment ID already exists!");
        return;
    }

    input.clear();

    println!("Enter Patient ID:");
    io::stdin().read_line(&mut input).unwrap();

    let patient_id: u32 = match input.trim().parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Invalid Patient ID!");
            return;
        }
    };

    if !patients.iter().any(|p| p.patient_id == patient_id) {
        println!("Patient does not exist!");
        return;
    }

    input.clear();

    println!("Enter Doctor ID:");
    io::stdin().read_line(&mut input).unwrap();

    let doctor_id: u32 = match input.trim().parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Invalid Doctor ID!");
            return;
        }
    };

    match doctors.iter().find(|d| d.doctor_id == doctor_id) {
        Some(doctor) => {
            if !doctor.availability {
                println!("Doctor is currently not available!");
                return;
            }
        }
        None => {
            println!("Doctor does not exist!");
            return;
        }
    }

    let mut appointment_date = String::new();

    println!("Enter Appointment Date (DD-MM-YYYY):");
    io::stdin().read_line(&mut appointment_date).unwrap();

    if appointment_date.trim().is_empty() {
        println!("Appointment date cannot be empty!");
        return;
    }

    let mut appointment_time = String::new();

    println!("Enter Appointment Time (HH:MM):");
    io::stdin().read_line(&mut appointment_time).unwrap();

    if appointment_time.trim().is_empty() {
        println!("Appointment time cannot be empty!");
        return;
    }

    let appointment = Appointment::new(
        appointment_id,
        patient_id,
        doctor_id,
        appointment_date.trim().to_string(),
        appointment_time.trim().to_string(),
    );

    appointments.push(appointment);

    println!("Appointment booked successfully!");
}

pub fn view_all_appointments(appointments: &Vec<Appointment>) {
    if appointments.is_empty() {
        println!("No appointments found!");
        return;
    }

    for appointment in appointments {
        appointment.display();
    }
}


pub fn search_by_patient_id(appointments: &Vec<Appointment>) {
    let mut input = String::new();

    println!("Enter Patient ID:");
    io::stdin().read_line(&mut input).unwrap();

    let patient_id: u32 = match input.trim().parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Invalid Patient ID!");
            return;
        }
    };

    let mut found = false;

    for appointment in appointments {
        if appointment.patient_id == patient_id {
            appointment.display();
            found = true;
        }
    }

    if !found {
        println!("No appointments found for this patient!");
    }
}

pub fn search_by_doctor_id(appointments: &Vec<Appointment>) {
    let mut input = String::new();

    println!("Enter Doctor ID:");
    io::stdin().read_line(&mut input).unwrap();

    let doctor_id: u32 = match input.trim().parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Invalid Doctor ID!");
            return;
        }
    };

    let mut found = false;

    for appointment in appointments {
        if appointment.doctor_id == doctor_id {
            appointment.display();
            found = true;
        }
    }

    if !found {
        println!("No appointments found for this doctor!");
    }
}

pub fn reschedule_appointment(appointments: &mut Vec<Appointment>) {
    let mut input = String::new();

    println!("Enter Appointment ID to reschedule:");
    io::stdin().read_line(&mut input).unwrap();

    let appointment_id: u32 = match input.trim().parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Invalid Appointment ID!");
            return;
        }
    };

    match appointments.iter_mut().find(|a| a.appointment_id == appointment_id) {
        Some(appointment) => {
            if appointment.status != AppointmentStatus::Scheduled {
                println!("Only scheduled appointments can be rescheduled!");
                return;
            }

            let mut date = String::new();

            println!("Enter New Date (DD-MM-YYYY):");
            io::stdin().read_line(&mut date).unwrap();

            if date.trim().is_empty() {
                println!("Date cannot be empty!");
                return;
            }

            let mut time = String::new();

            println!("Enter New Time (HH:MM):");
            io::stdin().read_line(&mut time).unwrap();

            if time.trim().is_empty() {
                println!("Time cannot be empty!");
                return;
            }

            appointment.appointment_date = date.trim().to_string();
            appointment.appointment_time = time.trim().to_string();

            println!("Appointment rescheduled successfully!");
        }
        None => {
            println!("Appointment not found!");
        }
    }
}


pub fn cancel_appointment(appointments: &mut Vec<Appointment>) {
    let mut input = String::new();

    println!("Enter Appointment ID to cancel:");
    io::stdin().read_line(&mut input).unwrap();

    let appointment_id: u32 = match input.trim().parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Invalid Appointment ID!");
            return;
        }
    };

    match appointments.iter_mut().find(|a| a.appointment_id == appointment_id) {
        Some(appointment) => {
            if appointment.status != AppointmentStatus::Scheduled {
                println!("Only scheduled appointments can be cancelled!");
                return;
            }

            appointment.status = AppointmentStatus::Cancelled;

            println!("Appointment cancelled successfully!");
        }
        None => {
            println!("Appointment not found!");
        }
    }
}


pub fn complete_appointment(appointments: &mut Vec<Appointment>) {
    let mut input = String::new();

    println!("Enter Appointment ID to complete:");
    io::stdin().read_line(&mut input).unwrap();

    let appointment_id: u32 = match input.trim().parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Invalid Appointment ID!");
            return;
        }
    };

    match appointments.iter_mut().find(|a| a.appointment_id == appointment_id) {
        Some(appointment) => {
            if appointment.status != AppointmentStatus::Scheduled {
                println!("Only scheduled appointments can be completed!");
                return;
            }

            appointment.status = AppointmentStatus::Completed;

            println!("Appointment marked as completed!");
        }
        None => {
            println!("Appointment not found!");
        }
    }
}


pub fn patient_appointment_history(appointments: &Vec<Appointment>) {
    let mut input = String::new();

    println!("Enter Patient ID:");
    io::stdin().read_line(&mut input).unwrap();

    let patient_id: u32 = match input.trim().parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Invalid Patient ID!");
            return;
        }
    };

    let mut found = false;

    println!("Patient Appointment History:");

    for appointment in appointments {
        if appointment.patient_id == patient_id {
            appointment.display();
            found = true;
        }
    }

    if !found {
        println!("No appointment history found for this patient!");
    }
}

pub fn doctor_appointment_history(appointments: &Vec<Appointment>) {
    let mut input = String::new();

    println!("Enter Doctor ID:");
    io::stdin().read_line(&mut input).unwrap();

    let doctor_id: u32 = match input.trim().parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Invalid Doctor ID!");
            return;
        }
    };

    let mut found = false;

    println!("Doctor Appointment History:");

    for appointment in appointments {
        if appointment.doctor_id == doctor_id {
            appointment.display();
            found = true;
        }
    }

    if !found {
        println!("No appointment history found for this doctor!");
    }
}

pub fn book_appointment_record(
    appointments: &mut Vec<Appointment>,
    patients: &[Patient],
    doctors: &[Doctor],
    appointment: Appointment,
) -> Result<(), HospitalError> {

    if appointments.iter().any(|a| a.appointment_id == appointment.appointment_id) {
        return Err(HospitalError::InvalidAppointment);
    }

    // Check whether patient exists
    let patient = patients
        .iter()
        .find(|p| p.patient_id == appointment.patient_id)
        .ok_or(HospitalError::PatientNotFound)?;

    if patient.status != PatientStatus::Active {
        return Err(HospitalError::PatientInactive);
    }

    let doctor = doctors
        .iter()
        .find(|d| d.doctor_id == appointment.doctor_id)
        .ok_or(HospitalError::DoctorNotFound)?;

    if !doctor.availability {
        return Err(HospitalError::DoctorUnavailable);
    }

    let slot_booked = appointments.iter().any(|a| {
        a.doctor_id == appointment.doctor_id
            && a.appointment_date == appointment.appointment_date
            && a.appointment_time == appointment.appointment_time
            && a.status != AppointmentStatus::Cancelled
    });

    if slot_booked {
        return Err(HospitalError::SlotAlreadyBooked);
    }

    appointments.push(appointment);

    Ok(())
}


pub fn reschedule_appointment_record(
    appointments: &mut Vec<Appointment>,
    appointment_id: u32,
    new_date: String,
    new_time: String,
) -> Result<(), HospitalError> {

    let index = appointments
        .iter()
        .position(|a| a.appointment_id == appointment_id)
        .ok_or(HospitalError::AppointmentNotFound)?;

    if appointments[index].status != AppointmentStatus::Scheduled {
        return Err(HospitalError::InvalidAppointment);
    }

    if new_date.trim().is_empty() || new_time.trim().is_empty() {
        return Err(HospitalError::InvalidAppointment);
    }

    let doctor_id = appointments[index].doctor_id;

    let slot_booked = appointments.iter().enumerate().any(|(i, a)| {
        i != index
            && a.doctor_id == doctor_id
            && a.appointment_date == new_date
            && a.appointment_time == new_time
            && a.status != AppointmentStatus::Cancelled
    });

    if slot_booked {
        return Err(HospitalError::SlotAlreadyBooked);
    }

    appointments[index].appointment_date = new_date;
    appointments[index].appointment_time = new_time;

    Ok(())
}

pub fn cancel_appointment_record(
    appointments: &mut Vec<Appointment>,
    appointment_id: u32,
) -> Result<(), HospitalError> {

    let appointment = appointments
        .iter_mut()
        .find(|a| a.appointment_id == appointment_id)
        .ok_or(HospitalError::AppointmentNotFound)?;

    if appointment.status != AppointmentStatus::Scheduled {
        return Err(HospitalError::InvalidAppointment);
    }

    appointment.status = AppointmentStatus::Cancelled;

    Ok(())
}

pub fn complete_appointment_record(
    appointments: &mut Vec<Appointment>,
    appointment_id: u32,
) -> Result<(), HospitalError> {

    let appointment = appointments
        .iter_mut()
        .find(|a| a.appointment_id == appointment_id)
        .ok_or(HospitalError::AppointmentNotFound)?;

    if appointment.status != AppointmentStatus::Scheduled {
        return Err(HospitalError::InvalidAppointment);
    }

    appointment.status = AppointmentStatus::Completed;

    Ok(())
}
