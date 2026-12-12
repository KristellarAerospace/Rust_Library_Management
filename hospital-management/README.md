# Hospital Appointment & Patient Management System

A console-based Hospital Appointment & Patient Management System built in Rust. Hospital staff can register and manage patients, maintain doctor profiles and availability, book/reschedule/cancel/complete appointments with full business-rule validation, and generate operational reports.

## Project Structure

```text
hospital-management/
├── Cargo.toml
├── README.md
├── src/
│   ├── lib.rs
│   ├── main.rs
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
    ├── patient_tests.rs
    ├── doctor_tests.rs
    └── appointment_tests.rs
```

## Prerequisites & Setup

- Rust toolchain (`rustc` and `cargo`, Rust 2024 edition)

Build the project:

```bash
cargo build
```

Run the interactive console application:

```bash
cargo run
```

Run the Section 11 Practical Examination Demo directly:

```bash
cargo run -- --demo
```

Run all automated integration tests:

```bash
cargo test
```

## Rust Concepts Implemented

- **Structs**: `Patient`, `Doctor`, `Appointment`, `AppointmentFeeView`, `HospitalStorage`, and `DoctorAppointmentStats` model domain entities, repositories, and report summaries with clear separation between models and services.
- **Enums**: `Gender` (`Male`, `Female`, `Other`), `PatientStatus` (`Active`, `Inactive`), `AppointmentStatus` (`Scheduled`, `Completed`, `Cancelled`), and `HospitalError` represent fixed business states and domain errors safely instead of raw strings.
- **Traits**:
  - `DisplayInfo` prints formatted details for `Patient`, `Doctor`, `Appointment`, and `AppointmentFeeView`.
  - `Validatable` validates required fields, IDs, age bounds, phone digits, and non-negative fees before records enter storage.
  - `Calculable` computes consultation fees on `Doctor` and `AppointmentFeeView` (returning `0.0` for cancelled appointments and the doctor's fee otherwise).
- **Generics**: `find_by_id<T, F>` and `find_by_id_mut<T, F>` in `src/storage.rs` reuse a single generic lookup across `Patient`, `Doctor`, and `Appointment` slices.
- **Iterators**: Service search and reporting methods use `find()`, `filter()`, `map()`, `collect()`, and `fold()` (e.g., `total_completed_revenue` filters completed appointments, maps to doctor fees, and sums with `fold()`).
- **Error Handling**: Operations that can fail return `Result<T, HospitalError>` and propagate errors with `?`, while optional lookups return `Option<&T>`.
