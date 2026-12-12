# Hospital Appointment & Patient Management System

A modular console-based Rust application built for **Week 2 – Assignment E**, implementing patient management, doctor management, appointment scheduling with business-rule enforcement, iterator-driven operational reporting, and integration tests.

## Project Structure

```text
hospital-management/
├── Cargo.toml
├── README.md
├── src/
│   ├── lib.rs
│   ├── main.rs
│   ├── errors.rs
│   ├── storage.rs
│   ├── traits.rs
│   ├── models/
│   │   ├── mod.rs
│   │   ├── patient.rs
│   │   ├── doctor.rs
│   │   └── appointment.rs
│   └── services/
│       ├── mod.rs
│       ├── patient_service.rs
│       ├── doctor_service.rs
│       └── appointment_service.rs
└── tests/
    ├── patient_tests.rs
    ├── doctor_tests.rs
    └── appointment_tests.rs
```

## Setup & Execution Commands

Requires a stable Rust toolchain with Cargo (no external crate dependencies).

Build the project:

```bash
cargo build
```

Run the interactive console application:

```bash
cargo run
```

Run all integration tests:

```bash
cargo test
```

Check formatting and lints:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

## Features

- **Patient Management:** Register patients, list all or name-sorted patients, search by ID or name, update details, deactivate patients, and filter active/inactive patients.
- **Doctor Management:** Add doctors, display all doctors, search by ID or specialization, update information, and toggle availability.
- **Appointment Management:** Book appointments, view all or chronologically sorted appointments, search history by patient ID or doctor ID, reschedule, cancel, and complete appointments.
- **Business Rules & Error Handling:** Enforces unique IDs, active-patient and available-doctor prerequisites, double-booking prevention per doctor/date/time slot, slot release upon cancellation, and valid state transitions using `HospitalError` and `Result`.
- **Operational Reports:** Summarizes completed and cancelled appointments, counts completed appointments, lists cancelled appointments, calculates total completed revenue, builds daily appointment schedules, and produces doctor-wise appointment statistics.

## Rust Concepts Used

- **Structs & Enums:** `Patient`, `Doctor`, `Appointment`, `BillableAppointment`, `DoctorAppointmentStats`, and `HospitalStorage` model the domain and state, while `Gender`, `PatientStatus`, `AppointmentStatus`, and `HospitalError` represent fixed domain states and error variants instead of raw strings.
- **Traits:** `DisplayInfo` prints formatted details for models, `Validatable` validates field invariants before mutating storage, and `Calculable` computes consultation fees on `Doctor` and `BillableAppointment`.
- **Generics:** `find_by_id<T, F>` and `find_by_id_mut<T, F>` in `src/storage.rs` accept a slice and an ID-extractor closure `F: Fn(&T) -> u32` so patient, doctor, and appointment lookups share a single generic implementation.
- **Iterators:** Service functions use `iter()`, `filter()`, `map()`, `find()`, `collect()`, and `fold()` (including `fold(0.0, |acc, fee| acc + fee)` for completed appointment revenue) to filter records, inspect history, and aggregate reports.
