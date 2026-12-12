# Hospital Appointment & Patient Management System

A console-based hospital management system built with Rust, implementing patient management, doctor management, appointment scheduling, and reporting features.

## Project Overview

This system allows hospital staff to:
- Register and manage patients (active/inactive status)
- Maintain doctor records with specializations and availability
- Schedule, reschedule, cancel, and complete appointments
- Enforce business rules (patient must be active, doctor must be available, no double-booking)
- Generate operational reports (revenue, daily reports, doctor statistics)

## Features

### Patient Management
- Register new patients with ID, name, age, phone, gender
- Search patients by ID or name
- Update patient details
- Activate/deactivate patients
- View active/inactive patient lists

### Doctor Management
- Add doctors with ID, name, specialization, consultation fee
- Search doctors by ID or specialization
- Update doctor information
- Toggle doctor availability

### Appointment Management
- Book appointments with validation (active patient, available doctor, free time slot)
- View all appointments
- Search by patient ID or doctor ID
- Reschedule appointments
- Cancel appointments (releases time slot)
- Complete appointments
- Appointment history for patients and doctors

### Business Rules Enforced
- Unique IDs for patients, doctors, and appointments
- Patient must be registered and active
- Doctor must exist and be available
- No double-booking for same doctor/date/time
- Cancelled slots can be rebooked
- Completed appointments cannot be cancelled
- Cancelled appointments cannot be completed

### Reports
- Completed and cancelled appointments list
- Daily appointment report
- Doctor-wise appointment statistics
- Total revenue from completed appointments
- Count of completed appointments

## Project Structure

```
hospital-management/
├── Cargo.toml
├── src/
│   ├── main.rs              # Console menu-driven interface
│   ├── models/
│   │   ├── mod.rs
│   │   ├── patient.rs       # Patient struct, Gender, PatientStatus enums
│   │   ├── doctor.rs        # Doctor struct
│   │   └── appointment.rs   # Appointment struct, AppointmentStatus enum
│   ├── services/
│   │   ├── mod.rs
│   │   ├── patient_service.rs    # Patient business logic
│   │   ├── doctor_service.rs     # Doctor business logic
│   │   └── appointment_service.rs # Appointment business logic
│   ├── traits.rs            # DisplayInfo, Validatable, Calculable traits + generic find_by_id
│   ├── errors.rs            # HospitalError enum with custom error types
│   └── storage.rs           # JSON file persistence using Serde
└── tests/
    ├── patient_tests.rs     # 11 patient tests
    ├── doctor_tests.rs      # 10 doctor tests
    └── appointment_tests.rs # 23 appointment tests (business rules)
```

## Rust Concepts Implemented

### Enums
- `Gender` (Male, Female, Other)
- `PatientStatus` (Active, Inactive)
- `AppointmentStatus` (Scheduled, Completed, Cancelled)

### Traits
- `DisplayInfo` - Display formatted information for all models
- `Validatable` - Validate required fields and constraints
- `Calculable` - Calculate fees (appointments use doctor's consultation fee)
- Generic `find_by_id<T, F>` function for searching by ID

### Generics
- `find_by_id<T, F>(items: &[T], id: u32, get_id: F) -> Option<&T>`
- Works for patients, doctors, and appointments

### Iterators
- `map()` - Transform records, extract values
- `filter()` - Select by status, doctor, specialization, date
- `find()` - Locate matching records
- `collect()` - Collect filtered results into vectors
- `fold()` - Calculate total revenue from completed appointments

### Error Handling
- Custom `HospitalError` enum with variants for all failure modes
- `Result<T, E>` for fallible operations
- `Option<T>` for optional search results
- `?` operator for error propagation
- No panics on invalid input

### Modules
- Clear separation: models, services, traits, errors, storage
- Each file has single responsibility

## Setup Instructions

### Prerequisites
- Rust 1.70+ (install from [rustup.rs](https://rustup.rs/))

### Building and Running

```bash
# Navigate to project directory
cd week-2

# Build the project
cargo build

# Run the application
cargo run

# Run tests
cargo test
```

## Execution Commands

```bash
# Build only
cargo build

# Run the interactive console application
cargo run

# Run all tests with output
cargo test -- --nocapture

# Run specific test file
cargo test --test patient_tests
cargo test --test doctor_tests
cargo test --test appointment_tests
```

## Sample Usage

1. Start the application: `cargo run`
2. Navigate menus using numbers (1-5 for main menu)
3. Register patients (option 1 → 1)
4. Add doctors (option 2 → 1)
5. Book appointments (option 3 → 1)
6. View reports (option 4)

## Testing

The project includes **44 unit tests** covering:
- Patient registration, validation, search, update, activation/deactivation
- Doctor registration, validation, search, update, availability
- Appointment booking with all business rules
- Appointment rescheduling, cancellation, completion
- State transitions (cancelled → rebookable, completed → not cancellable)
- Reports (revenue, daily, statistics)

All tests pass:
```
cargo test
# running 44 tests
# test result: ok. 44 passed; 0 failed
```

## Data Persistence

Data is automatically saved to/loaded from JSON files in the `data/` directory:
- `data/patients.json`
- `data/doctors.json`
- `data/appointments.json`

## License

Educational project for Rust practical assignment.