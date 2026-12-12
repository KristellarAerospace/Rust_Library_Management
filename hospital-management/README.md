# Hospital Appointment & Patient Management System

A console-based Hospital Appointment & Patient Management System written in pure Rust (`edition = "2021"`, zero external crate dependencies). It enables hospital staff to register and manage patients, maintain doctor profiles and availability, book/reschedule/complete/cancel appointments with strict business-rule enforcement, generate operational and revenue reports, and persist records to JSON.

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

## Setup & Execution Commands

Ensure Rust (`rustc` and `cargo`) is installed. On Windows with the `x86_64-pc-windows-msvc` target, run commands from a Developer Command Prompt for Visual Studio (or ensure `link.exe` from Visual Studio Build Tools is on `PATH`).

```bash
cd hospital-management
cargo build
cargo run
cargo test
```

## Core Rust Concepts Applied

### 1. Structs & Enums
- **Domain Structs**: `Patient`, `Doctor`, `Appointment`, `BillableAppointment`, `DoctorAppointmentStats`, and `HospitalStorage` cleanly separate entities, billing views, statistics, and persistence.
- **State & Classification Enums**:
  - `Gender` (`Male`, `Female`, `Other`)
  - `PatientStatus` (`Active`, `Inactive`)
  - `AppointmentStatus` (`Scheduled`, `Completed`, `Cancelled`)
  Using enums eliminates invalid arbitrary strings and allows exhaustive `match` state-transition checks.

### 2. Traits
Defined in `src/traits.rs`:
- `DisplayInfo`: Implemented on `Patient`, `Doctor`, and `Appointment` for uniform console formatting.
- `Validatable`: Implemented on `Patient`, `Doctor`, and `Appointment` to verify IDs (`> 0`), non-empty names/specializations, age bounds (`1..=130`), phone format, non-negative finite consultation fees, and `YYYY-MM-DD` / `HH:MM` slot formats.
- `Calculable`: Implemented on `Doctor` (returning `consultation_fee`) and `BillableAppointment` (returning the doctor's fee for `Scheduled`/`Completed` appointments and `0.0` for `Cancelled` ones).

### 3. Generics
Defined in `src/traits.rs`:
- `find_by_id<T, F>(items: &[T], id: u32, get_id: F) -> Option<&T>` (along with `find_by_id_mut`) provides reusable ID lookups across `PatientService`, `DoctorService`, and `AppointmentService` without duplicating search loops.

### 4. Iterators
Used throughout `src/services/`:
- `find()`: Locating records by ID (`find_by_id`).
- `filter()` & `collect()`: Filtering active/inactive patients, searching patients by name, filtering doctors by specialization, selecting appointments by patient/doctor/date/status, and building doctor-wise statistics.
- `map()` & `fold()`: Transforming completed appointments into consultation fees via `BillableAppointment::calculate_fee()` and accumulating total revenue with `.fold(0.0, |acc, fee| acc + fee)`.

### 5. Ownership-Aware Services & Error Handling
- `PatientService`, `DoctorService`, and `AppointmentService` own their respective `Vec<T>` collections. `AppointmentService` borrows `&PatientService` and `&DoctorService` immutably when validating bookings or generating reports, avoiding shared mutable state.
- `HospitalError` in `src/errors.rs` models domain and validation failures (`PatientNotFound`, `DoctorNotFound`, `AppointmentNotFound`, `PatientInactive`, `DoctorUnavailable`, `SlotAlreadyBooked`, `InvalidAppointment`, duplicate IDs, validation, and storage errors). Operations return `Result<T, HospitalError>` or `Option<&T>` and never panic on invalid input.

### 6. Bonus Features Implemented
- Pure-Rust JSON save/load persistence (`HospitalStorage::save_to_json` / `load_from_json`).
- Chronological patient and doctor appointment history (`get_patient_history`, `get_doctor_history`).
- Patients sorted by name and appointments sorted by date/time.
- Doctor-wise appointment statistics (`doctor_wise_statistics`) and daily appointment reports.

## Sample Output (Business Rule Verification & Reporting)

```text
Select an option: 1
Appointment ID (positive integer): 1001
Patient ID: 1
Doctor ID: 101
Appointment Date (YYYY-MM-DD): 2026-12-20
Appointment Time (HH:MM, 24h): 10:00
[OK] Appointment 1001 booked successfully. Consultation Fee: $150.00

Select an option: 6
Enter Appointment ID to cancel: 1001
[OK] Appointment 1001 cancelled.

Select an option: 1
Appointment ID (positive integer): 1002
Patient ID: 2
Doctor ID: 101
Appointment Date (YYYY-MM-DD): 2026-12-20
Appointment Time (HH:MM, 24h): 10:00
[OK] Appointment 1002 booked successfully. Consultation Fee: $150.00

Select an option: 1
Appointment ID (positive integer): 1003
Patient ID: 1
Doctor ID: 101
Appointment Date (YYYY-MM-DD): 2026-12-20
Appointment Time (HH:MM, 24h): 10:00
[ERROR] The selected date and time slot is already booked for this doctor.

Select an option: 7
Enter Appointment ID to complete: 1002
[OK] Appointment 1002 marked as completed.

Select an option: 6
Enter Appointment ID to cancel: 1002
[ERROR] Invalid appointment operation or status transition.

=== Completed & Cancelled Appointments Report ===
Completed Appointments (1):
Appointment [ID: 1002] | Patient ID: 2 | Doctor ID: 101 | Date: 2026-12-20 | Time: 10:00 | Status: Completed

Cancelled Appointments (1):
Appointment [ID: 1001] | Patient ID: 1 | Doctor ID: 101 | Date: 2026-12-20 | Time: 10:00 | Status: Cancelled

Total Completed Appointments: 1
Total Consultation Revenue: $150.00
```
