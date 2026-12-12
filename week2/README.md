# Week 2 - Hospital Appointment and Patient Management System

## Project Description

This project is a command-line hospital management application written in Rust. It manages patients, doctors, and appointments using in-memory vectors.

## Features

### Patient Management

- Register and display patients
- Search patients by ID or name
- Update patient details
- Activate or deactivate patients
- Filter patients by status

### Doctor Management

- Add and display doctors
- Search doctors by ID or specialization
- Update doctor details
- Change doctor availability

### Appointment Management

- Book appointments
- Search and view appointments
- Reschedule, cancel, or complete appointments
- View patient and doctor appointment history
- Prevent duplicate patient, doctor, or time-slot conflicts

## Project Structure

- `src/main.rs` - Terminal menu and application entry point
- `src/lib.rs` - Library module exports
- `src/models/` - Patient, doctor, and appointment data models
- `src/services/` - Patient, doctor, and appointment operations
- `src/storage.rs` - Shared storage and search helpers
- `src/traits.rs` - Display, validation, and calculation traits
- `src/errors.rs` - Hospital error types
- `tests/` - Integration tests

## Requirements

- Rust toolchain
- Cargo

Verify that Rust is available:

```powershell
rustc --version
cargo --version
```

## Build Instructions

Open a terminal in the Week 2 project directory:

```powershell
cd "week2"
cargo build
```

## Run Instructions

Run the application:

```powershell
cargo run
```

Choose an option from the terminal menu and follow the prompts.

## Testing

Run the complete test suite:

```powershell
cargo test
```

The tests cover patient, doctor, and appointment records, validation, searching, status changes, booking, rescheduling, cancellation, and completion.

## Known Limitations

- Records are stored only in memory and are lost when the application exits.
- The application has no database or file-based persistence.
- The interface is text-based and runs in a terminal.
- There is no authentication or role-based access control.
