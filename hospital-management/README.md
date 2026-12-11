# Hospital Appointment & Patient Management System

A modular, idiomatic, console-based **Hospital Appointment & Patient Management System** written in Rust using only the Rust standard library (`std`) with plain-text file database persistence (`hospital_db.txt`).

## Overview

This application manages hospital patients, doctors, and appointments while strictly enforcing domain validation, appointment slot conflict detection, and valid appointment lifecycle state transitions. It separates domain models, shared traits, custom errors, centralized storage, service-layer business rules, analytics/reporting, and interactive CLI I/O into cleanly decoupled modules.

## Feature List

### Patient Management
- Register new patients with validation (non-empty name, valid age `1..=150`, valid phone format, unique ID).
- Display all patients (in registration order or sorted alphabetically by name).
- Search patients by ID (via generic search) or by partial name (case-insensitive).
- Update patient details atomically (invalid updates never partially mutate state).
- Deactivate active patients.
- Filter and display active and inactive patients separately.

### Doctor Management
- Add doctors with validation (non-empty name and specialization, positive finite consultation fee, unique ID).
- Display all doctors.
- Search doctors by ID or specialization (case-insensitive).
- Update doctor details atomically while preserving availability.
- Toggle doctor availability independently of occupied appointment time slots.

### Appointment Management
- Book appointments enforcing all mandatory hospital business rules:
  1. Unique appointment IDs.
  2. Patient must exist and have `Active` status.
  3. Doctor must exist and have `availability == true`.
  4. No double-booking: a doctor cannot hold two non-cancelled appointments in the same `(date, time)` slot.
  5. Cancelling a scheduled appointment releases the doctor's time slot for rebooking.
  6. Completed appointments cannot be cancelled.
  7. Cancelled appointments cannot be completed.
  8. Strict appointment state machine (`Scheduled -> Completed`, `Scheduled -> Cancelled`, rescheduling permitted only while `Scheduled`).
  9. Rescheduling validates date/time format and checks slot conflicts before modifying the record.
  10. Failed operations leave in-memory storage completely unchanged.
- View all appointments (insertion order or sorted chronologically by date & time).
- Search appointments by patient ID or doctor ID.
- Display chronological appointment history for a patient or doctor.

### Reports & Analytics
- Completed appointments list and total completed count.
- Cancelled appointments list with resolved patient and doctor names.
- Total consultation revenue from completed appointments calculated via `fold()`.
- Daily appointment report for a validated `YYYY-MM-DD` date.
- Doctor-wise appointment statistics (total, scheduled, completed, cancelled counts, and completed revenue).
- Doctors grouped alphabetically or searched by specialization.
- Active patients report.

## Technology & Rust Concepts Used

- **Language**: Rust (Edition 2021), zero external dependencies (`std` only).
- **Traits (`src/traits.rs`)**:
  - `DisplayInfo`: Implemented on `Patient`, `Doctor`, `Appointment`, and `DoctorAppointmentStats` to format entities consistently across CLI views and reports.
  - `Validatable`: Implemented on `Patient`, `Doctor`, and `Appointment` to enforce field and calendar/time invariants before any state mutation.
  - `Calculable`: Implemented on `Doctor` and invoked during fee lookup and completed appointment revenue aggregation.
- **Generics (`src/storage.rs`)**:
  - `find_by_id<T, F>(items: &[T], id: u32, get_id: F) -> Option<&T>` (and mutable companion `find_by_id_mut`) powers ID lookups across patients, doctors, and appointments without duplicating search logic.
  - `ReportService::format_records<T: DisplayInfo>` formats slices of any displayable entity generically.
- **Iterators (`src/services/report_service.rs` & services)**:
  - `filter()`: Selects active/inactive patients, completed/cancelled appointments, specialization matches, and daily schedules.
  - `map()`: Transforms models into display strings, resolves doctor consultation fees, and computes per-doctor statistics.
  - `find()`: Locates individual patients, doctors, and appointments by ID inside `find_by_id` and report enrichment.
  - `collect()`: Materializes filtered and transformed collections into `Vec` results.
  - `fold()`: Sums consultation fees across completed appointments to compute hospital-wide and doctor-wise revenue.
- **Error Handling (`src/errors.rs`)**:
  - Custom `HospitalError` enum implementing `Display` and `std::error::Error` (`PatientNotFound`, `DoctorNotFound`, `AppointmentNotFound`, `PatientInactive`, `DoctorUnavailable`, `SlotAlreadyBooked`, `InvalidAppointment`, `DuplicatePatientId`, `DuplicateDoctorId`, `DuplicateAppointmentId`, `InvalidInput`, `StorageError`).
  - Fallible operations return `HospitalResult<T>` (`Result<T, HospitalError>`), optional searches return `Option<&T>`, and errors propagate cleanly with `?` so invalid user input never panics or crashes the CLI.
- **Plain-Text File Database (`hospital_db.txt` & `src/storage.rs`)**:
  - Automatically loads existing records at startup via `HospitalStorage::open` and atomically writes updates back to `hospital_db.txt` after every successful service mutation (with in-memory rollback if a disk write fails).
  - Uses a human-readable pipe-delimited record format with backslash escaping (`PATIENT|...`, `DOCTOR|...`, `APPOINTMENT|...`), while preserving pure in-memory mode (`HospitalStorage::new()`) for fast isolated tests.

## Project Architecture

```text
hospital-management/
├── Cargo.toml
├── README.md
├── hospital_db.txt                 # Plain-text database storing patients, doctors, appointments
├── src/
│   ├── lib.rs                      # Library crate root exposing public modules
│   ├── main.rs                     # Thin binary entry point invoking CLI
│   ├── cli.rs                      # Interactive menu-driven console interface
│   ├── traits.rs                   # DisplayInfo, Validatable, Calculable traits
│   ├── errors.rs                   # HospitalError enum and HospitalResult alias
│   ├── storage.rs                  # Centralized HospitalStorage, text DB persistence & generic find_by_id
│   ├── models/
│   │   ├── mod.rs
│   │   ├── patient.rs              # Patient, Gender, PatientStatus
│   │   ├── doctor.rs               # Doctor
│   │   └── appointment.rs          # Appointment, AppointmentStatus, date/time validators
│   └── services/
│       ├── mod.rs
│       ├── patient_service.rs      # Patient business logic
│       ├── doctor_service.rs       # Doctor business logic
│       ├── appointment_service.rs  # Appointment rules, slot checks, state transitions
│       └── report_service.rs       # Analytics and iterator-driven reports
└── tests/
    ├── patient_tests.rs            # Patient registration, search, update, deactivation tests
    ├── doctor_tests.rs             # Doctor creation, validation, search, availability tests
    ├── appointment_tests.rs        # Booking rules, state transitions, rescheduling, reports
    └── storage_tests.rs            # Plain-text database round-trip, escaping, and corruption tests
```

## Prerequisites

- Rust toolchain (`rustc` and `cargo`, version 1.70+ recommended). Verify with:
  ```bash
  rustc --version
  cargo --version
  ```

## Installation & Build Instructions

Navigate to the project directory and build:

```bash
cd hospital-management
cargo build
```

## Running the Application

```bash
cd hospital-management
cargo run
```

## Running Automated Tests

```bash
cd hospital-management
cargo test
```

Check code formatting with:

```bash
cd hospital-management
cargo fmt --check
```

## Sample CLI Usage

```text
============================================================
      Hospital Appointment & Patient Management System
============================================================

------------------------ MAIN MENU -------------------------
1. Patient Management
2. Doctor Management
3. Appointment Management
4. Reports & Analytics
5. Exit
------------------------------------------------------------
Select an option (1-5): 1

-------------------- PATIENT MANAGEMENT --------------------
1. Register New Patient
...
0. Back to Main Menu
------------------------------------------------------------
Select an option (0-9): 1

--- Register New Patient ---
Patient ID (positive integer): 101
Full Name: Alice Johnson
Age (1-150): 32
Phone Number: 555-0101
Gender (Male/Female/Other or M/F/O): Female
Success: Patient registered successfully
  Patient [ID: 101] | Name: Alice Johnson | Age: 32 | Gender: Female | Phone: 555-0101 | Status: Active
```

Booking an appointment with a registered active patient and available doctor:

```text
--- Book Appointment ---
Appointment ID (positive integer): 301
Patient ID: 101
Doctor ID: 201
Appointment Date (YYYY-MM-DD): 2026-12-20
Appointment Time (HH:MM, 24-hour): 10:00
Success: Appointment booked successfully
  Appointment [ID: 301] | Patient ID: 101 | Doctor ID: 201 | Date: 2026-12-20 | Time: 10:00 | Status: Scheduled | Fee: $150.00
```

Generating the revenue report after completing the appointment:

```text
--- Consultation Revenue Summary ---
Completed Appointments : 1
Total Revenue          : $150.00
```
