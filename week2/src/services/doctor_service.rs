use std::io;
use crate::models::doctor::Doctor;
use crate::traits::Validatable;

pub fn add_doctor(doctors: &mut Vec<Doctor>) {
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

    if doctors.iter().any(|d| d.doctor_id == doctor_id) {
        println!("Doctor ID already exists!");
        return;
    }

    let mut name = String::new();

    println!("Enter Doctor Name:");
    io::stdin().read_line(&mut name).unwrap();

    if name.trim().is_empty() {
        println!("Name cannot be empty!");
        return;
    }

    let mut specialization = String::new();

    println!("Enter Doctor Specialization:");
    io::stdin().read_line(&mut specialization).unwrap();

    if specialization.trim().is_empty() {
        println!("Specialization cannot be empty!");
        return;
    }

    let mut fee_input = String::new();

    println!("Enter Consultation Fee:");
    io::stdin().read_line(&mut fee_input).unwrap();

    let consultation_fee: f64 = match fee_input.trim().parse::<f64>() {
        Ok(value) if value >= 0.0 && value.is_finite() => value,
        _ => {
            println!("Invalid Consultation Fee!");
            return;
        }
    };

    let doctor = Doctor::new(
        doctor_id,
        name.trim().to_string(),
        specialization.trim().to_string(),
        consultation_fee,
    );

    doctors.push(doctor);

    println!("Doctor added successfully!");
}

pub fn display_all_doctors(doctors: &Vec<Doctor>) {
    if doctors.is_empty() {
        println!("No doctors registered!");
        return;
    }

    for doctor in doctors {
        doctor.display();
    }
}

pub fn search_doctor_by_id(doctors: &Vec<Doctor>) {
    let mut input = String::new();

    println!("Enter Doctor ID to search:");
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
            println!("Doctor found:");
            doctor.display();
        }
        None => {
            println!("Doctor not found!");
        }
    }
}

pub fn search_doctor_by_specialization(doctors: &Vec<Doctor>) {
    let mut input = String::new();

    println!("Enter Specialization to search:");
    io::stdin().read_line(&mut input).unwrap();

    let specialization = input.trim().to_lowercase();

    if specialization.is_empty() {
        println!("Specialization cannot be empty!");
        return;
    }

    let mut found = false;

    for doctor in doctors {
        if doctor.specialization.to_lowercase().contains(&specialization) {
            doctor.display();
            found = true;
        }
    }

    if !found {
        println!("No doctor found with this specialization!");
    }
}

pub fn display_doctors_by_specialization(doctors: &Vec<Doctor>) {
    let mut input = String::new();

    println!("Enter Specialization:");
    io::stdin().read_line(&mut input).unwrap();

    let specialization = input.trim().to_lowercase();

    if specialization.is_empty() {
        println!("Specialization cannot be empty!");
        return;
    }

    let mut found = false;

    for doctor in doctors {
        if doctor.specialization.to_lowercase() == specialization {
            doctor.display();
            found = true;
        }
    }

    if !found {
        println!("No doctors found in this specialization!");
    }
}

pub fn update_doctor(doctors: &mut Vec<Doctor>) {
    let mut input = String::new();

    println!("Enter Doctor ID to update:");
    io::stdin().read_line(&mut input).unwrap();

    let doctor_id: u32 = match input.trim().parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Invalid Doctor ID!");
            return;
        }
    };

    match doctors.iter_mut().find(|d| d.doctor_id == doctor_id) {
        Some(doctor) => {
            println!("Enter new name (press Enter to keep current):");

            let mut name = String::new();
            io::stdin().read_line(&mut name).unwrap();

            if !name.trim().is_empty() {
                doctor.name = name.trim().to_string();
            }

            println!("Enter new specialization (press Enter to keep current):");

            let mut specialization = String::new();
            io::stdin().read_line(&mut specialization).unwrap();

            if !specialization.trim().is_empty() {
                doctor.specialization = specialization.trim().to_string();
            }

            println!("Enter new consultation fee (press Enter to keep current):");

            let mut fee_input = String::new();
            io::stdin().read_line(&mut fee_input).unwrap();

            if !fee_input.trim().is_empty() {
                match fee_input.trim().parse::<f64>() {
                    Ok(fee) if fee >= 0.0 && fee.is_finite() => {
                        doctor.consultation_fee = fee;
                    }
                    _ => {
                        println!("Invalid fee! Keeping previous fee.");
                    }
                }
            }

            println!("Doctor information updated successfully!");
        }
        None => {
            println!("Doctor not found!");
        }
    }
}

pub fn change_doctor_availability(doctors: &mut Vec<Doctor>) {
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

    match doctors.iter_mut().find(|d| d.doctor_id == doctor_id) {
        Some(doctor) => {
            println!("Select Availability:");
            println!("1. Available");
            println!("2. Not Available");

            let mut availability_input = String::new();
            io::stdin().read_line(&mut availability_input).unwrap();

            match availability_input.trim() {
                "1" => {
                    doctor.availability = true;
                    println!("Doctor is now available!");
                }
                "2" => {
                    doctor.availability = false;
                    println!("Doctor is now not available!");
                }
                _ => {
                    println!("Invalid selection!");
                }
            }
        }
        None => {
            println!("Doctor not found!");
        }
    }
}

pub fn add_doctor_record(
    doctors: &mut Vec<Doctor>,
    doctor: Doctor,
) -> Result<(), String> {
    if doctors.iter().any(|d| d.doctor_id == doctor.doctor_id) {
        return Err("Doctor ID already exists!".to_string());
    }

    doctor.validate()?;

    doctors.push(doctor);

    Ok(())
}

pub fn find_doctor_by_id(
    doctors: &[Doctor],
    doctor_id: u32,
) -> Option<&Doctor> {
    doctors
        .iter()
        .find(|doctor| doctor.doctor_id == doctor_id)
}