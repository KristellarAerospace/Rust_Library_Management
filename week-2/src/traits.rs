//! The three behaviours the models share. I kept the signatures exactly as the
//! assignment gives them.

/// Prints one record as a single table row.
pub trait DisplayInfo {
    fn display_info(&self);
}

/// Checks required fields and value ranges before a record enters storage.
pub trait Validatable {
    /// # Errors
    /// A human-readable reason when a field is missing or out of range.
    fn validate(&self) -> Result<(), String>;
}

/// Anything that has a fee attached. Only `Doctor` implements it: an
/// appointment's fee is its doctor's consultation fee, and I look that up at
/// report time instead of copying it onto every appointment.
pub trait Calculable {
    fn calculate_fee(&self) -> f64;
}
