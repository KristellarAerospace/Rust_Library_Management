# Hospital Appointment & Patient Management System

A console-based Rust application for managing hospital patients, doctors and appointments. It demonstrates modular Rust design, structs, enums, traits, generics, iterators, ownership-aware service methods, custom errors and automated tests.

## Features

### Patient management
- Register patients with ID, name, age, phone, gender and active status.
- List, search by ID or name, update and deactivate patients.
- Filter active and inactive patients.

### Doctor management
- Add and list doctors with specialization and consultation fee.
- Search doctors by name or specialization.
- Filter by specialization, update details and change availability.

### Appointment management
- Book, list, search by patient/doctor, reschedule, cancel and complete appointments.
- Reject duplicate appointment IDs, inactive patients, unavailable/missing doctors and occupied doctor time slots.
- A cancelled appointment releases its time slot.
- Completed or cancelled appointments cannot be transitioned again through cancel/complete operations.

### Reports
- Completed and cancelled appointment lists.
- Completed appointment count.
- Revenue from completed appointments, calculated using `map()` and `fold()`.
- Daily appointment report and doctor appointment ID listing.

## Project structure

```text
hospital-management/
├── Cargo.toml
├── README.md
├── src/
│   ├── main.rs
│   ├── lib.rs
│   ├── errors.rs
│   ├── traits.rs
│   ├── storage.rs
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
    └── hospital_tests.rs
```

## Rust concepts used

- **Structs:** `Patient`, `Doctor`, `Appointment` model the main records.
- **Enums:** `Gender`, `PatientStatus` and `AppointmentStatus` represent fixed states.
- **Traits:** `DisplayInfo`, `Validatable` and `Calculable` provide common behavior.
- **Generics:** `find_by_id<T, F>()` performs reusable ID-based lookup for different record types.
- **Iterators:** `filter()` selects records, `find()` locates records, `map()` extracts/transforms values, `collect()` builds result collections and `fold()` totals consultation revenue.
- **Error handling:** `HospitalError`, `Result` and `?` provide meaningful failures without terminating the application for expected business-rule errors.
- **Modules:** Models, services, storage, traits and errors are separated by responsibility.

## Requirements

- Rust stable toolchain
- Cargo (installed with Rust)

## Run the project

Open a terminal in the project directory and execute:

```bash
cargo build
cargo run
cargo test
```

## Console menu

The application provides menu options to register patients, add doctors, book appointments, display records, cancel/complete/reschedule appointments and generate summary reports. Enter `0` to exit.

## Sample demonstration flow

1. Register patient ID `1` (for example, Asha, age 29).
2. Register patient ID `2` (for example, Ravi, age 34).
3. Add doctor ID `10` (for example, Dr Rao, Cardiology, fee 700).
4. Book appointment ID `100` for patient `1`, doctor `10`, date `2026-12-15`, time `10:00`.
5. Try booking another appointment for doctor `10` at the same date and time; it should be rejected.
6. Cancel appointment `100` and book another appointment in that released slot; it should succeed.
7. Complete a scheduled appointment and try cancelling it; the invalid transition should be rejected.
8. Open Reports to view completed/cancelled appointments and completed consultation revenue.

## Notes and scope

- Records are held in memory and reset when the application exits. Persistent JSON storage is an optional extension, not included in this version.
- Date and time are stored as strings, matching the assignment data model. The application checks that they are not empty; it does not implement calendar/time-zone validation.
- This is an educational console project, not a production hospital information system. Do not enter real patient information.
