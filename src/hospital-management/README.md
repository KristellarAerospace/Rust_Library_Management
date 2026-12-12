# Hospital Appointment & Patient Management System

A simple console-based Rust application to manage patients, doctors and appointments.

## Run the project

Install Rust and Cargo. Open the project folder in VS Code and run:

```bash
cargo build
cargo run
cargo test
```

## Rust concepts used

- Structs: Patient, Doctor, Appointment and Hospital store data.
- Enums: Gender, PatientStatus, AppointmentStatus and HospitalError represent fixed choices.
- Traits: DisplayInfo prints details, Validatable checks data and Calculable returns a doctor's fee.
- Generics: find_by_id searches different record types using the same function.
- Iterators: find searches, filter selects, collect creates vectors, map extracts fees and fold adds revenue.
- Result and Option handle failed operations and missing records. The ? operator passes errors back to the caller.
- Borrowing: &self reads records and &mut self changes records without moving the hospital.

## Design decisions

Records are stored in vectors and reset when the program exits. No external libraries are needed. IDs are positive, ages are 0–120, and phone numbers are 10 digits. Dates use YYYY-MM-DD and times use 24-hour HH:MM. New patients are active, and new appointments are scheduled. Updating patient details keeps their existing status, and doctor availability has a separate menu option. A completed appointment still occupies its time slot; cancellation releases a slot. Rescheduling requires an active patient and available doctor. Revenue uses the doctor's current consultation fee, rather than a historical price snapshot. Optional JSON persistence and sorting are not included.

## Demonstration

Register two patients, add two doctors, and book an appointment. Cancel it and book a new appointment in the same slot. Try booking another appointment in the occupied slot. Complete the new appointment and try to cancel it. Open Reports to display completed and cancelled appointments and calculate revenue.

Take screenshots of these steps after running the project. The integration tests are in the tests folder.

The source modules are declared in `src/main.rs`. Integration test files use `#[path]` to access the same source modules without adding a `src/lib.rs` file.
