use crate::errors::HospitalResult;

/// Formats domain model details for display in listings, searches, and reports.
pub trait DisplayInfo {
    fn display_info(&self) -> String;
}

/// Validates required fields and domain constraints on a model.
pub trait Validatable {
    fn validate(&self) -> HospitalResult<()>;
}

/// Calculates the applicable consultation fee for a billable entity.
pub trait Calculable {
    fn calculate_fee(&self) -> f64;
}
