/// Displays formatted details of a domain entity to standard output.
pub trait DisplayInfo {
    fn display_info(&self);
}

/// Validates required fields and value constraints on a domain entity.
pub trait Validatable {
    fn validate(&self) -> Result<(), String>;
}

/// Calculates a consultation or appointment fee.
pub trait Calculable {
    fn calculate_fee(&self) -> f64;
}
