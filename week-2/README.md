# Week 2 – Hospital Appointment & Patient Management System

A menu-driven console app in Rust for hospital front-desk staff. It registers patients, keeps doctor records, books, reschedules, cancels and completes appointments, and prints reports. It enforces every booking rule in the assignment, and invalid input gets an error message, never a crash.

## Build and run

```bash
cargo build
cargo run            # start the menu; type m to show it again, 0 to exit
cargo test           # 21 integration tests
cargo clippy --all-targets -- -D warnings
```

No external crates are needed.

## Project layout

```
src/
├── main.rs                  menu loop: reads input, calls Storage, prints results
├── lib.rs                   declares the modules so tests/ can use them
├── models/                  Patient, Doctor, Appointment and their enums
├── services/                every operation, as impl Storage blocks, one file per entity
├── traits.rs                DisplayInfo, Validatable, Calculable
├── errors.rs                HospitalError
└── storage.rs               Storage (owns all records) and the generic find_by_id
tests/                       patient_tests.rs, doctor_tests.rs, appointment_tests.rs
```

The services never print anything. They return `Option` or `Result`, and `main.rs` decides what to show. That's what lets the tests call them directly.

## How the Rust concepts are used

- **Structs:** `Patient`, `Doctor`, `Appointment` hold the record fields listed in the assignment. `Storage` owns three `Vec`s of them.
- **Enums:** `Gender`, `PatientStatus` and `AppointmentStatus` replace free-text states, so a typo can't create a fourth status. `HospitalError` lists every failure.
- **Traits:**
  - `DisplayInfo` prints one table row per record. Each model also has a matching `HEADER` constant.
  - `Validatable` checks IDs, names, the phone number (7–15 digits), age, fee (finite, ≥ 0), date (`YYYY-MM-DD`) and time (`HH:MM`) before anything is stored.
  - `Calculable` is implemented by `Doctor`, and revenue is calculated from it.
- **Generics:**
  - `find_by_id<T, F>` (and a `_mut` twin) does every ID lookup for all three record types.
  - The menu's `show<T: DisplayInfo>` prints any list of records.
- **Iterators:**
  - `find` is used in `find_by_id`.
  - `filter` + `collect` select by status, patient, doctor, specialization and date.
  - `map` + `fold` add up revenue from completed appointments.
  - `filter_map` resolves each appointment's doctor.
  - `any` checks whether a slot is already taken.
- **Error handling:**
  - Every operation that can fail returns `Result<_, HospitalError>`.
  - Lookups return `Option`.
  - `?` passes errors up, both in the services and in the menu.
  - `impl From<String> for HospitalError` lets `validate()?` work directly.

## Business rules

- Appointment, patient and doctor IDs must each be unique (`DuplicateId`).
- To book, the patient must exist and be Active (`PatientNotFound`, `PatientInactive`), and the doctor must exist and be available (`DoctorNotFound`, `DoctorUnavailable`).
- A doctor can't have two non-cancelled appointments at the same date and time (`SlotAlreadyBooked`). Cancelling an appointment frees its slot.
- Only `Scheduled` appointments can be rescheduled, cancelled or completed. `Completed` and `Cancelled` are final (`InvalidAppointment`).
- A failed reschedule leaves the appointment unchanged.

## Sample run (examiner scenario)

Prompts are trimmed for readability.

```
Registered patient 1.
Registered patient 2.
Added doctor 10.
Added doctor 11.

ID    Name                 Specialization          Fee  Available
10    Dr. Rao              Cardiology           500.00  yes
11    Dr. Iyer             Neurology            750.00  yes

Booked appointment 100.                                   (patient 1, doctor 10, 2026-01-10 10:00)
Cancelled appointment 100. The slot is free again.
Booked appointment 101.                                   (patient 2, same slot, accepted)
Error: doctor already has an appointment at that date and time   (102, same slot again)
Completed appointment 101.
Error: only Scheduled appointments can be rescheduled, cancelled or completed   (cancel 101)

Completed: 1
ID    Patient  Doctor  Date        Time   Status
101   2        10      2026-01-10  10:00  Completed

Cancelled: 1
ID    Patient  Doctor  Date        Time   Status
100   1        10      2026-01-10  10:00  Cancelled

Revenue from completed appointments: 500.00

Error: date '2026-1-10' must be YYYY-MM-DD
Error: 'abc' is not on the menu (type m to see it)
```

## Known limitations

- Data lives only in memory, so every run starts empty.
- A date's day is checked against 1–31, not against the real length of the month.
- Revenue uses each doctor's current fee, so changing a fee also re-prices past completed visits.
- Updating a patient or doctor means re-entering all their fields.
