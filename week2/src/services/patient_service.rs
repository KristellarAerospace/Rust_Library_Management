
use std::io;
use crate::traits::Validatable;

use crate::models::patient::{Gender, Patient, PatientStatus};

pub fn register_patient(patients: &mut Vec<Patient>) {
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

    if patients.iter().any(|p| p.patient_id == patient_id) {
        println!("Patient ID already exists!");
        return;
    }

    let mut name = String::new();

    println!("Enter Patient Name:");
    io::stdin().read_line(&mut name).unwrap();

    if name.trim().is_empty() {
        println!("Name cannot be empty!");
        return;
    }

    let mut age_input = String::new();

    println!("Enter Patient Age:");
    io::stdin().read_line(&mut age_input).unwrap();

    let age: u8 = match age_input.trim().parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Invalid Age!");
            return;
        }
    };

    let mut phone = String::new();

    println!("Enter Phone Number:");
    io::stdin().read_line(&mut phone).unwrap();

    if phone.trim().is_empty() {
        println!("Phone number cannot be empty!");
        return;
    }

    let mut gender_input = String::new();

    println!("Select Gender:");
    println!("1. Male");
    println!("2. Female");
    println!("3. Other");

    io::stdin().read_line(&mut gender_input).unwrap();

    let gender = match gender_input.trim() {
        "1" => Gender::Male,
        "2" => Gender::Female,
        "3" => Gender::Other,
        _ => {
            println!("Invalid Gender!");
            return;
        }
    };

    let patient = Patient::new(
        patient_id,
        name.trim().to_string(),
        age,
        phone.trim().to_string(),
        gender,
    );

    patients.push(patient);

    println!("Patient registered successfully!");
}

pub fn display_all_patients(patients: &Vec<Patient>) {
    if patients.is_empty() {
        println!("No patients registered!");
        return;
    }

    for patient in patients {
        patient.display();
    }
}


pub fn search_by_id(patients: &Vec<Patient>) {
    let mut input = String::new();

    println!("Enter Patient ID to search:");
    io::stdin().read_line(&mut input).unwrap();

    let patient_id: u32 = match input.trim().parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Invalid Patient ID!");
            return;
        }
    };

    match patients.iter().find(|p| p.patient_id == patient_id) {
        Some(patient) => {
            println!("Patient found:");
            patient.display();
        }
        None => {
            println!("Patient not found!");
        }
    }
}


pub fn search_by_name(patients: &Vec<Patient>) {
    let mut input = String::new();

    println!("Enter Patient Name to search:");
    io::stdin().read_line(&mut input).unwrap();

    let search_name = input.trim().to_lowercase();

    if search_name.is_empty() {
        println!("Name cannot be empty!");
        return;
    }

    let mut found = false;

    for patient in patients {
        if patient.name.to_lowercase().contains(&search_name) {
            patient.display();
            found = true;
        }
    }

    if !found {
        println!("Patient not found!");
    }
}


pub fn update_patient(patients: &mut Vec<Patient>) {
    let mut input = String::new();

    println!("Enter Patient ID to update:");
    io::stdin().read_line(&mut input).unwrap();

    let patient_id: u32 = match input.trim().parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Invalid Patient ID!");
            return;
        }
    };

    match patients.iter_mut().find(|p| p.patient_id == patient_id) {
        Some(patient) => {
            println!("Enter new name (leave empty to keep current):");

            let mut name = String::new();
            io::stdin().read_line(&mut name).unwrap();

            if !name.trim().is_empty() {
                patient.name = name.trim().to_string();
            }

            println!("Enter new age (leave empty to keep current):");

            let mut age_input = String::new();
            io::stdin().read_line(&mut age_input).unwrap();

            if !age_input.trim().is_empty() {
                match age_input.trim().parse::<u8>() {
                    Ok(age) => patient.age = age,
                    Err(_) => {
                        println!("Invalid Age! Keeping previous age.");
                    }
                }
            }

            println!("Enter new phone number (leave empty to keep current):");

            let mut phone = String::new();
            io::stdin().read_line(&mut phone).unwrap();

            if !phone.trim().is_empty() {
                patient.phone = phone.trim().to_string();
            }

            println!("Select new gender:");
            println!("1. Male");
            println!("2. Female");
            println!("3. Other");
            println!("Press Enter to keep current gender:");

            let mut gender_input = String::new();
            io::stdin().read_line(&mut gender_input).unwrap();

            match gender_input.trim() {
                "1" => patient.gender = Gender::Male,
                "2" => patient.gender = Gender::Female,
                "3" => patient.gender = Gender::Other,
                "" => {}
                _ => println!("Invalid Gender! Keeping previous gender."),
            }

            println!("Patient details updated successfully!");
        }
        None => {
            println!("Patient not found!");
        }
    }
}


pub fn deactivate_patient(patients: &mut Vec<Patient>) {
    let mut input = String::new();

    println!("Enter Patient ID to deactivate:");
    io::stdin().read_line(&mut input).unwrap();

    let patient_id: u32 = match input.trim().parse() {
        Ok(value) => value,
        Err(_) => {
            println!("Invalid Patient ID!");
            return;
        }
    };

    match patients.iter_mut().find(|p| p.patient_id == patient_id) {
        Some(patient) => {
            patient.status = PatientStatus::Inactive;
            println!("Patient deactivated successfully!");
        }
        None => {
            println!("Patient not found!");
        }
    }
}


pub fn display_by_status(patients: &Vec<Patient>) {
    let mut input = String::new();

    println!("Select Patient Status:");
    println!("1. Active");
    println!("2. Inactive");

    io::stdin().read_line(&mut input).unwrap();

    let status = match input.trim() {
        "1" => PatientStatus::Active,
        "2" => PatientStatus::Inactive,
        _ => {
            println!("Invalid Status!");
            return;
        }
    };

    let mut found = false;

    for patient in patients {
        if patient.status == status {
            patient.display();
            found = true;
        }
    }

    if !found {
        println!("No patients found with the selected status!");
    }
}


pub fn display_active(patients: &Vec<Patient>) {
    let active_patients: Vec<&Patient> = patients
        .iter()
        .filter(|p| p.status == PatientStatus::Active)
        .collect();

    if active_patients.is_empty() {
        println!("No active patients found!");
        return;
    }

    for patient in active_patients {
        patient.display();
    }
}
pub fn register_patient_record(
    patients: &mut Vec<Patient>,
    patient: Patient,
) -> Result<(), String> {
    if patients.iter().any(|p| p.patient_id == patient.patient_id) {
        return Err("Patient ID already exists!".to_string());
    }

    patient.validate().map_err(|error| error)?;

    patients.push(patient);

    Ok(())
}

pub fn find_patient_by_id(
    patients: &[Patient],
    patient_id: u32,
) -> Option<&Patient> {
    patients
        .iter()
        .find(|patient| patient.patient_id == patient_id)
}