# Hospital Management System

A Rust console application for managing patients, doctors, and appointments.
The application uses an in-memory repository and is organized as both a library
and a command-line executable.

## Features

### Patient management
- Register patients with a unique ID, name, age, 10-digit phone number, and gender
- View all patients or search by ID or name
- Update patient details
- Deactivate patients
- Filter patients by active or inactive status

### Doctor management
- Add doctors with a unique ID, name, specialization, consultation fee, and availability
- View all doctors or search by ID or specialization
- Update doctor details
- Change doctor availability
- Group doctors by specialization

### Appointment management
- Book appointments with an optional custom ID or an automatically generated ID
- Validate appointment date and time formats
- Prevent duplicate patient, doctor, and appointment IDs
- Prevent booking inactive patients or unavailable doctors
- Prevent overlapping appointments for the same doctor
- Reschedule, cancel, and complete scheduled appointments
- Search appointments by patient or doctor
- View sorted patient and doctor appointment histories

### Reports
- List completed and cancelled appointments
- Count completed appointments
- List cancelled appointments
- Calculate revenue from completed appointments

## Data and validation

All records are stored in memory while the application is running. Data is lost
when the program exits.

Validation rules include:
- Patient names and doctor names/specializations cannot be empty
- Patient age must be between 0 and 120
- Phone numbers must contain exactly 10 digits
- Consultation fees must be finite and greater than zero
- Dates must use `YYYY-MM-DD` format
- Times must use 24-hour `HH:MM` format

Cancelled appointments are not included in doctor-slot conflicts. The sample
appointment slot can be booked again after it is cancelled.

## Requirements

- Rust and Cargo (Rust edition 2021)
- No external Cargo dependencies

Install Rust from https://rustup.rs/ if Cargo is not already available.

## Build and run

From the project root:

```bash
cargo build
cargo run
```

The executable starts with an interactive menu. Choose **Load Sample Data** to
load two sample patients, two doctors, and one appointment.

## Tests

Run the complete test suite with:

```bash
cargo test
```

The integration tests cover patient, doctor, appointment, and storage behavior,
including validation, duplicate IDs, status changes, appointment conflicts,
revenue calculation, and sorted appointment histories.

## Project structure

```text
src/
├── lib.rs                          Library module exports
├── main.rs                         Interactive console menus
├── errors.rs                       HospitalError type
├── storage.rs                      Repository, ID lookup, and ID counter
├── traits.rs                       Display, validation, and fee traits
├── models/
│   ├── patient.rs                  Patient and patient status
│   ├── doctor.rs                   Doctor
│   └── appointment.rs             Appointment, status, and details
└── services/
    ├── patient_service.rs          Patient operations
    ├── doctor_service.rs           Doctor operations
    └── appointment_service.rs      Appointment operations and reports
tests/
├── patient_tests.rs
├── doctor_tests.rs
├── appointment_tests.rs
└── storage_tests.rs
```
