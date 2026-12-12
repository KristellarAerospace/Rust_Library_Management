/// Trait for formatting and printing model details to the console.
pub trait DisplayInfo {
    fn display_info(&self);
}

/// Trait for validating required fields and domain constraints before storing or updating records.
pub trait Validatable {
    fn validate(&self) -> Result<(), String>;
}

/// Trait for computing consultation fees for doctors or billable appointments.
pub trait Calculable {
    fn calculate_fee(&self) -> f64;
}

/// Generic helper to search any slice of records by `u32` ID using a key-extractor closure.
pub fn find_by_id<T, F>(items: &[T], id: u32, get_id: F) -> Option<&T>
where
    F: Fn(&T) -> u32,
{
    items.iter().find(|item| get_id(item) == id)
}

/// Generic mutable counterpart to `find_by_id` for in-place record updates.
pub fn find_by_id_mut<T, F>(items: &mut [T], id: u32, get_id: F) -> Option<&mut T>
where
    F: Fn(&T) -> u32,
{
    items.iter_mut().find(|item| get_id(item) == id)
}
