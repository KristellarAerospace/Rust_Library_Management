# Hospital Appointment & Patient Management System

A menu-driven console application in Rust for registering patients, keeping
doctor records, scheduling appointments and producing basic reports.

## Setup and execution

Requires Rust 1.85 or newer (edition 2024). The first build downloads `serde`
and `serde_json`.

```sh
cd wk2
cargo build
cargo run
cargo test
```

The program starts with no records. **Save** writes `hospital_data.json` in the
current directory and **Load** reads it back. Nothing is saved automatically.

## Project structure

```
src/
  main.rs        menus
  input.rs       console input helpers
  lib.rs         library root, used by main.rs and the tests
  models/        Patient, Doctor, Appointment
  services/      business rules, and the generic find_by_id
  traits.rs      DisplayInfo, Validatable, Calculable
  errors.rs      HospitalError
  storage.rs     JSON save and load
tests/           integration tests, with shared sample data in common/
```

## Business rules

- IDs are unique for patients, doctors and appointments.
- Booking needs a registered, active patient and an existing, available doctor.
- A doctor has one appointment per date and time. Scheduled and completed
  appointments hold their slot; cancelled ones release it.
- Only a scheduled appointment can be rescheduled, cancelled or completed.
- Rescheduling re-checks the patient, doctor and new slot. If it is rejected,
  the appointment is unchanged.
- Dates are `YYYY-MM-DD` and must exist; times are `HH:MM` (24-hour). Slots
  match on the exact time, as appointments have no duration.
- Patients are deactivated, never deleted. Deactivating a patient or marking a
  doctor unavailable does not cancel appointments already booked.

`Appointment` has one field beyond the specification, `fee`: the doctor's fee
at the time of booking. A later fee change does not alter past revenue.

## How the Rust concepts are used

**Structs.** `Patient`, `Doctor` and `Appointment` hold the data. Each service
owns a `Vec` of one of them and lends records out as `&T`, so they can only be
changed through methods that enforce the rules. `AppointmentService::book`
borrows the other two services to check a booking.

**Enums.** `Gender`, `PatientStatus` and `AppointmentStatus` replace free-text
states. `HospitalError` lists every way an operation can fail.

**Traits.**

| Trait | Implemented by | Used for |
|-------|----------------|----------|
| `DisplayInfo` | all three models | printing a record |
| `Validatable` | all three models | checking fields before storing |
| `Calculable` | `Doctor`, `Appointment` | the fee booked, and revenue |

**Generics.** `find_by_id<T, F>` in `services/mod.rs` is used by all three
services. The menus also use `show<T: DisplayInfo>` and `prompt_parsed<T: FromStr>`.

**Iterators.** `filter` selects by status, doctor, specialization and date;
`find` locates records; `map` builds doctor statistics; `collect` gathers
results; `fold` totals revenue.

**Errors.** Fallible operations return `Result<_, HospitalError>` and propagate
with `?`. Lookups where absence is normal return `Option`. The menu prints the
error and carries on.

## Sample output

Text captured from a run of the program.

Booking an occupied slot:

```
Appointment ID: 102
Patient ID: 1
Doctor ID: 10
Date (YYYY-MM-DD): 2026-12-15
Time (HH:MM): 10:00
Error: The doctor already has an appointment in that time slot.
```

Cancelling a completed appointment:

```
Appointment ID: 101
Error: Invalid appointment: a completed appointment cannot be cancelled.
```

Completed and cancelled report. Appointment 101 took the slot that cancelling
appointment 100 released:

```
Completed appointments (1)
Appointment #101 | patient 2 | doctor 10 | 2026-12-15 10:00 | Completed | fee 800.00

Cancelled appointments (1)
Appointment #100 | patient 1 | doctor 10 | 2026-12-15 10:00 | Cancelled | fee 800.00
```

Revenue and doctor statistics:

```
Completed appointments: 1
Total revenue: 800.00

Dr. Meera Iyer (#10) | scheduled 0 | completed 1 | cancelled 1 | revenue 800.00
Dr. Arjun Nair (#20) | scheduled 0 | completed 0 | cancelled 0 | revenue 0.00
```
