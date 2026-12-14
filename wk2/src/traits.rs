//! Behaviour shared by the models.

/// Prints a record's details on one line.
pub trait DisplayInfo {
    fn display_info(&self);
}

/// Checks required fields and value ranges.
pub trait Validatable {
    fn validate(&self) -> Result<(), String>;
}

/// Calculates the fee that a record represents.
pub trait Calculable {
    fn calculate_fee(&self) -> f64;
}
