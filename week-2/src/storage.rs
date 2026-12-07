//! In-memory storage, plus the generic ID search every service uses.
//!
//! I store each kind in a plain `Vec`. A map would make ID lookups O(log n),
//! but the assignment fixes `find_by_id` to take a slice. A hospital desk deals
//! with hundreds of records, not millions, so a linear scan is fine and
//! insertion order stays as the display order for free.

use crate::models::{Appointment, Doctor, Patient};

/// Owns every record. The fields are `pub(crate)` so only the services can
/// mutate them. Outside code has to go through methods that enforce the rules.
#[derive(Debug, Default)]
pub struct Storage {
    pub(crate) patients: Vec<Patient>,
    pub(crate) doctors: Vec<Doctor>,
    pub(crate) appointments: Vec<Appointment>,
}

/// Returns the first item whose ID (pulled out by `get_id`) equals `id`, or
/// `None`. A missing record isn't an error at this level: the caller decides
/// whether "not found" is a failure. O(n).
pub fn find_by_id<T, F>(items: &[T], id: u32, get_id: F) -> Option<&T>
where
    F: Fn(&T) -> u32,
{
    items.iter().find(|item| get_id(item) == id)
}

/// Same search, but hands back `&mut T` so the services can edit in place
/// without cloning the record.
pub fn find_by_id_mut<T, F>(items: &mut [T], id: u32, get_id: F) -> Option<&mut T>
where
    F: Fn(&T) -> u32,
{
    items.iter_mut().find(|item| get_id(item) == id)
}
