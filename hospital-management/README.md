# Hospital Appointment & Patient Management System

A beginner-friendly Rust console application for the Week 4 practical assignment.

## Requirements
- Rust and Cargo installed
- No external crates are required

## Run
```powershell
cd hospital-management
cargo build
cargo run
cargo test
```

## Menu features
Patient registration/listing/deactivation; doctor registration/listing; appointment booking, listing, cancellation, completion and rescheduling; completed/cancelled and daily reports.

## Rust concepts demonstrated
- **Structs and enums:** Patient, Doctor, Appointment and their fixed states.
- **Traits:** DisplayInfo, Validatable and Calculable.
- **Generics:** `find_by_id<T, F>` searches different record types by ID.
- **Iterators:** filter/find/filter_map/fold/collect are used for reports and searching.
- **Error handling:** operations return `Result`; searches return `Option`; errors are propagated with `?` inside service functions.

## Notes
This starter project stores data in memory. Data resets when the program exits. Date and time are accepted as strings in `YYYY-MM-DD` and `HH:MM` format; the program does not yet validate calendar correctness. Update patient/doctor fields and add persistence (for example JSON) as further improvements.
